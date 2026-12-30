use std::{
    error::Error,
    fs::File,
    io::Write,
    os::fd::{FromRawFd, IntoRawFd, OwnedFd},
    sync::{Arc, Barrier, mpsc},
    thread,
};

use pollster::FutureExt;
use wgpu::util::DeviceExt;

const BUFFER_SIZE: u64 = 1024 * 1024 * 256;

fn get_device_and_queue_sync() -> (wgpu::Device, wgpu::Queue) {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        flags: wgpu::InstanceFlags::VALIDATION,
        backends: wgpu::Backends::VULKAN,
        backend_options: Default::default(),
        memory_budget_thresholds: Default::default(),
        display: None,
    })
    .request_adapter(&Default::default())
    .block_on()
    .expect("failed to request adapter")
    .request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits {
            max_buffer_size: BUFFER_SIZE,
            ..Default::default()
        },
        ..Default::default()
    })
    .block_on()
    .expect("failed to request device")
}

fn main() -> Result<(), Box<dyn Error>> {
    thread::scope(|scope| {
        #[derive(Debug)]
        struct ExportedMemory {
            memory_fd: OwnedFd,
            memory_type_index: u32,
        }

        let (tx, rx) = mpsc::channel::<ExportedMemory>();
        let barrier = Arc::new(Barrier::new(2));
        let exporter_barrier = barrier.clone();
        let importer_barrier = barrier.clone();

        // write and export thread
        scope.spawn(move || {
            let (device, queue) = get_device_and_queue_sync();

            // SAFETY: The resource will not be destroyed
            let hal = unsafe {
                device
                    .as_hal::<wgpu::hal::vulkan::Api>()
                    .expect("Must be Vulkan")
            };

            let memory_type_index = unsafe {
                hal.shared_instance()
                    .raw_instance()
                    .get_physical_device_memory_properties(hal.raw_physical_device())
                    .memory_types_as_slice()
                    .iter()
                    .enumerate()
                    .find(|(_, ty)| {
                        ty.property_flags
                            .contains(ash::vk::MemoryPropertyFlags::DEVICE_LOCAL)
                    })
                    .expect("No suitable memory type found")
                    .0 as u32
            };

            let ash_memory = unsafe {
                hal.raw_device()
                    .allocate_memory(
                        &ash::vk::MemoryAllocateInfo::default()
                            .memory_type_index(memory_type_index)
                            .allocation_size(BUFFER_SIZE)
                            .push_next(
                                &mut ash::vk::ExportMemoryAllocateInfo::default().handle_types(
                                    ash::vk::ExternalMemoryHandleTypeFlags::OPAQUE_FD,
                                ),
                            ),
                        None,
                    )
                    .unwrap()
            };

            let ash_buffer = unsafe {
                hal.raw_device()
                    .create_buffer(
                        &ash::vk::BufferCreateInfo::default()
                            .flags(ash::vk::BufferCreateFlags::empty())
                            .size(BUFFER_SIZE)
                            .usage(wgpu::hal::vulkan::conv::map_buffer_usage(
                                wgpu::BufferUses::COPY_DST,
                            ))
                            .sharing_mode(ash::vk::SharingMode::EXCLUSIVE)
                            .push_next(
                                &mut ash::vk::ExternalMemoryBufferCreateInfo::default()
                                    .handle_types(
                                        ash::vk::ExternalMemoryHandleTypeFlags::OPAQUE_FD,
                                    ),
                            ),
                        None,
                    )
                    .unwrap()
            };

            unsafe {
                hal.raw_device()
                    .bind_buffer_memory(ash_buffer, ash_memory, 0)
                    .unwrap()
            };

            // SAFETY: vkGetMemoryFd() returns FD that is owned by program
            let memory_fd = unsafe {
                OwnedFd::from_raw_fd(
                    ash::khr::external_memory_fd::Device::new(
                        hal.shared_instance().raw_instance(),
                        hal.raw_device(),
                    )
                    .get_memory_fd(
                        &ash::vk::MemoryGetFdInfoKHR::default()
                            .memory(ash_memory)
                            .handle_type(ash::vk::ExternalMemoryHandleTypeFlags::OPAQUE_FD),
                    )
                    .unwrap(),
                )
            };

            let shared = unsafe {
                device.create_buffer_from_hal::<wgpu::hal::vulkan::Api>(
                    wgpu::hal::vulkan::Buffer::from_raw_managed(
                        ash_buffer,
                        ash_memory,
                        0,
                        BUFFER_SIZE,
                    ),
                    &wgpu::BufferDescriptor {
                        label: Some("Shared buffer"),
                        mapped_at_creation: false,
                        size: BUFFER_SIZE,
                        usage: wgpu::BufferUsages::COPY_DST,
                    },
                )
            };

            tx.send(ExportedMemory {
                memory_fd,
                memory_type_index,
            })
            .unwrap();

            let mut data = Box::<[u8]>::new_uninit_slice(BUFFER_SIZE as usize);
            for (i, x) in data.iter_mut().enumerate() {
                x.write((i & 0xFF) as u8);
            }
            let staging = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Staging output buffer"),
                usage: wgpu::BufferUsages::COPY_SRC,
                // SAFETY: All values are initialized from the loop above
                contents: &unsafe { data.assume_init() },
            });

            let commands = {
                let mut encoder = device.create_command_encoder(&Default::default());
                encoder.copy_buffer_to_buffer(&staging, 0, &shared, 0, BUFFER_SIZE);
                encoder.finish()
            };

            device
                .poll(wgpu::PollType::Wait {
                    submission_index: queue.submit([commands]),
                    timeout: None,
                })
                .unwrap();

            exporter_barrier.wait();
        });

        // import and load thread
        scope.spawn(move || {
            let (device, queue) = get_device_and_queue_sync();

            let exported = rx
                .recv()
                .expect("returned from channel without receiving exported memory");

            // SAFETY: The resource will not be destroyed
            let hal = unsafe {
                device
                    .as_hal::<wgpu::hal::vulkan::Api>()
                    .expect("Must be Vulkan")
            };

            // SAFETY: FD get consumed by vkAllocateMemory()
            let ash_memory = unsafe {
                hal.raw_device()
                    .allocate_memory(
                        &ash::vk::MemoryAllocateInfo::default()
                            .allocation_size(BUFFER_SIZE)
                            .memory_type_index(exported.memory_type_index)
                            .push_next(
                                &mut ash::vk::ImportMemoryFdInfoKHR::default()
                                    .handle_type(ash::vk::ExternalMemoryHandleTypeFlags::OPAQUE_FD)
                                    .fd(exported.memory_fd.into_raw_fd()),
                            ),
                        None,
                    )
                    .unwrap()
            };

            let ash_buffer = unsafe {
                hal.raw_device()
                    .create_buffer(
                        &ash::vk::BufferCreateInfo::default()
                            .flags(ash::vk::BufferCreateFlags::empty())
                            .size(BUFFER_SIZE)
                            .usage(wgpu::hal::vulkan::conv::map_buffer_usage(
                                wgpu::BufferUses::COPY_SRC,
                            ))
                            .sharing_mode(ash::vk::SharingMode::EXCLUSIVE)
                            .push_next(
                                &mut ash::vk::ExternalMemoryBufferCreateInfo::default()
                                    .handle_types(
                                        ash::vk::ExternalMemoryHandleTypeFlags::OPAQUE_FD,
                                    ),
                            ),
                        None,
                    )
                    .unwrap()
            };

            unsafe {
                hal.raw_device()
                    .bind_buffer_memory(ash_buffer, ash_memory, 0)
                    .unwrap()
            };

            let shared = unsafe {
                device.create_buffer_from_hal::<wgpu::hal::vulkan::Api>(
                    wgpu::hal::vulkan::Buffer::from_raw_managed(
                        ash_buffer,
                        ash_memory,
                        0,
                        BUFFER_SIZE,
                    ),
                    &wgpu::BufferDescriptor {
                        label: Some("Shared buffer"),
                        mapped_at_creation: false,
                        size: BUFFER_SIZE,
                        usage: wgpu::BufferUsages::COPY_SRC,
                    },
                )
            };

            let staging = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Staging input buffer"),
                mapped_at_creation: false,
                size: BUFFER_SIZE,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            });

            let commands = {
                let mut encoder = device.create_command_encoder(&Default::default());
                encoder.copy_buffer_to_buffer(&shared, 0, &staging, 0, BUFFER_SIZE);
                encoder.finish()
            };

            importer_barrier.wait();
            queue.submit([commands]);

            let staging_mapped = staging.clone();
            staging.map_async(wgpu::MapMode::Read, .., move |err| {
                err.unwrap();

                File::create("output.bin")
                    .unwrap()
                    .write_all(&staging_mapped.get_mapped_range(..).unwrap())
                    .unwrap();

                staging_mapped.unmap();
            });
        });
    });

    Ok(())
}

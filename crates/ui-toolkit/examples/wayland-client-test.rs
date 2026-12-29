use std::{error::Error, os::raw::c_void, ptr::NonNull, sync::Arc};

use pollster::FutureExt;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle, WindowHandle,
};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_compositor, wl_display, wl_registry, wl_seat, wl_surface},
};
use wayland_protocols::{
    wp::tablet::zv2::client::{
        zwp_tablet_manager_v2, zwp_tablet_pad_dial_v2, zwp_tablet_pad_group_v2,
        zwp_tablet_pad_ring_v2, zwp_tablet_pad_strip_v2, zwp_tablet_pad_v2, zwp_tablet_seat_v2,
        zwp_tablet_tool_v2, zwp_tablet_v2,
    },
    xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base},
};

#[derive(Debug, Default)]
struct App;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for App {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: <wl_registry::WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for App {
    fn event(
        _state: &mut Self,
        proxy: &xdg_wm_base::XdgWmBase,
        event: <xdg_wm_base::XdgWmBase as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            xdg_wm_base::Event::Ping { serial } => proxy.pong(serial),
            _ => {}
        }
    }
}

impl Dispatch<zwp_tablet_seat_v2::ZwpTabletSeatV2, ()> for App {
    fn event(
        _: &mut Self,
        _: &zwp_tablet_seat_v2::ZwpTabletSeatV2,
        event: <zwp_tablet_seat_v2::ZwpTabletSeatV2 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwp_tablet_seat_v2::Event::ToolAdded { id: _ } => {
                println!("got new tablet tool");
            }
            _ => {}
        }
    }

    wayland_client::event_created_child!(App, zwp_tablet_seat_v2::ZwpTabletSeatV2, [
        zwp_tablet_seat_v2::EVT_TABLET_ADDED_OPCODE => (zwp_tablet_v2::ZwpTabletV2, ()),
        zwp_tablet_seat_v2::EVT_TOOL_ADDED_OPCODE => (zwp_tablet_tool_v2::ZwpTabletToolV2, ()),
        zwp_tablet_seat_v2::EVT_PAD_ADDED_OPCODE => (zwp_tablet_pad_v2::ZwpTabletPadV2, ()),
    ]);
}

impl Dispatch<zwp_tablet_tool_v2::ZwpTabletToolV2, ()> for App {
    fn event(
        _: &mut Self,
        _: &zwp_tablet_tool_v2::ZwpTabletToolV2,
        event: <zwp_tablet_tool_v2::ZwpTabletToolV2 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        println!("received tool event: {event:?}");
    }
}

impl Dispatch<zwp_tablet_pad_v2::ZwpTabletPadV2, ()> for App {
    fn event(
        _: &mut Self,
        _: &zwp_tablet_pad_v2::ZwpTabletPadV2,
        _: <zwp_tablet_pad_v2::ZwpTabletPadV2 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }

    wayland_client::event_created_child!(App, zwp_tablet_pad_v2::ZwpTabletPadV2, [
        zwp_tablet_pad_v2::EVT_GROUP_OPCODE => (zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2, ())
    ]);
}

impl Dispatch<zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2, ()> for App {
    fn event(
        _: &mut Self,
        _: &zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2,
        _: <zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }

    wayland_client::event_created_child!(App, zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2, [
        zwp_tablet_pad_group_v2::EVT_RING_OPCODE => (zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2, ()),
        zwp_tablet_pad_group_v2::EVT_STRIP_OPCODE => (zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2, ()),
        zwp_tablet_pad_group_v2::EVT_DIAL_OPCODE => (zwp_tablet_pad_dial_v2::ZwpTabletPadDialV2, ())
    ]);
}

wayland_client::delegate_noop!(App: ignore wl_compositor::WlCompositor);
wayland_client::delegate_noop!(App: ignore wl_seat::WlSeat);
wayland_client::delegate_noop!(App: ignore zwp_tablet_manager_v2::ZwpTabletManagerV2);
wayland_client::delegate_noop!(App: ignore zwp_tablet_pad_ring_v2::ZwpTabletPadRingV2);
wayland_client::delegate_noop!(App: ignore zwp_tablet_pad_strip_v2::ZwpTabletPadStripV2);
wayland_client::delegate_noop!(App: ignore zwp_tablet_pad_dial_v2::ZwpTabletPadDialV2);
wayland_client::delegate_noop!(App: ignore zwp_tablet_v2::ZwpTabletV2);
wayland_client::delegate_noop!(App: ignore wl_surface::WlSurface);
wayland_client::delegate_noop!(App: ignore xdg_surface::XdgSurface);
wayland_client::delegate_noop!(App: ignore xdg_toplevel::XdgToplevel);

#[derive(Debug)]
struct MyEpicWindowSurface {
    display: wl_display::WlDisplay,
    surface: wl_surface::WlSurface,
}

impl HasDisplayHandle for MyEpicWindowSurface {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let ptr = NonNull::new(self.display.id().as_ptr() as *mut c_void)
            .ok_or(HandleError::Unavailable)?;
        let raw = RawDisplayHandle::Wayland(WaylandDisplayHandle::new(ptr));
        Ok(unsafe { DisplayHandle::borrow_raw(raw) })
    }
}

impl HasWindowHandle for MyEpicWindowSurface {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let ptr = NonNull::new(self.surface.id().as_ptr() as *mut c_void)
            .ok_or(HandleError::Unavailable)?;
        let raw = RawWindowHandle::Wayland(WaylandWindowHandle::new(ptr));
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut event_queue) = registry_queue_init::<App>(&conn)?;
    let mut app = App::default();

    globals.contents().with_list(|globals| {
        println!("globals:");

        for global in globals {
            println!(
                "  {}: {} (v{})",
                global.name, global.interface, global.version
            );
        }
    });

    let compositor: wl_compositor::WlCompositor = globals.bind(&event_queue.handle(), 4..=5, ())?;
    let xdg_wm: xdg_wm_base::XdgWmBase = globals.bind(&event_queue.handle(), 0..=1, ())?;
    let main_seat: wl_seat::WlSeat = globals.bind(&event_queue.handle(), 2..=2, ())?;
    let tablet_manager: zwp_tablet_manager_v2::ZwpTabletManagerV2 =
        globals.bind(&event_queue.handle(), 2..=2, ())?;
    let _tablet_seat = tablet_manager.get_tablet_seat(&main_seat, &event_queue.handle(), ());

    let window_wl_surface = compositor.create_surface(&event_queue.handle(), ());
    let window_xdg_surface = xdg_wm.get_xdg_surface(&window_wl_surface, &event_queue.handle(), ());
    let window_top_level = window_xdg_surface.get_toplevel(&event_queue.handle(), ());
    window_top_level.set_title("hello wayland!".into());
    window_top_level.set_app_id("vn.io.nahara.WaylandClientTest".into());
    window_wl_surface.commit();

    let window_surface = Arc::new(MyEpicWindowSurface {
        display: conn.display(),
        surface: window_wl_surface,
    });

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
        Box::new(window_surface.clone()),
    ));
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .block_on()?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .block_on()?;
    let surface = instance.create_surface(window_surface.clone())?;
    surface.configure(
        &device,
        &wgpu::SurfaceConfiguration {
            format: *surface
                .get_capabilities(&adapter)
                .formats
                .first()
                .unwrap_or(&wgpu::TextureFormat::Rgba8Unorm),
            width: 1280,
            height: 720,
            alpha_mode: wgpu::CompositeAlphaMode::Opaque,
            color_space: wgpu::SurfaceColorSpace::Srgb,
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::AutoVsync,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: vec![],
        },
    );

    match surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(surface)
        | wgpu::CurrentSurfaceTexture::Suboptimal(surface) => {
            let mut encoder = device.create_command_encoder(&Default::default());
            let clear_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &surface.texture.create_view(&Default::default()),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::RED),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                    resolve_target: None,
                })],
                ..Default::default()
            });
            drop(clear_pass);
            queue.submit([encoder.finish()]);
            queue.present(surface);
        }

        wgpu::CurrentSurfaceTexture::Timeout => {}
        _ => todo!(),
    }

    loop {
        event_queue.blocking_dispatch(&mut app)?;
    }
}

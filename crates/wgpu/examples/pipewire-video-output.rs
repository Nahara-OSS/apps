use std::{error::Error, io::Cursor};

use pipewire::{
    context::ContextRc,
    main_loop::MainLoopRc,
    spa::{
        buffer::DataType,
        pod::{
            ChoiceValue, Object, Pod, Property, PropertyFlags, Value, deserialize::PodDeserializer,
            serialize::PodSerializer,
        },
        sys::{
            SPA_FORMAT_VIDEO_format, SPA_FORMAT_VIDEO_framerate, SPA_FORMAT_VIDEO_size,
            SPA_FORMAT_mediaSubtype, SPA_FORMAT_mediaType, SPA_MEDIA_SUBTYPE_raw,
            SPA_MEDIA_TYPE_video, SPA_PARAM_BUFFERS_blocks, SPA_PARAM_BUFFERS_buffers,
            SPA_PARAM_BUFFERS_size, SPA_PARAM_BUFFERS_stride, SPA_PARAM_Buffers,
            SPA_PARAM_EnumFormat, SPA_PARAM_Format, SPA_TYPE_OBJECT_Format,
            SPA_TYPE_OBJECT_ParamBuffers, SPA_VIDEO_FORMAT_BGRA,
        },
        utils::{Choice, ChoiceEnum, ChoiceFlags, Direction, Fraction, Id, Rectangle},
    },
    stream::StreamFlags,
};
use wgpu::util::AlignTo;

trait ValueExt {
    fn get_or_fixate_rect(&self) -> Option<Rectangle>;
}

impl ValueExt for Value {
    fn get_or_fixate_rect(&self) -> Option<Rectangle> {
        match self {
            Self::Rectangle(rect)
            | Self::Choice(ChoiceValue::Rectangle(Choice(_, ChoiceEnum::None(rect)))) => {
                Some(*rect)
            }

            Self::Choice(ChoiceValue::Rectangle(Choice(
                _,
                ChoiceEnum::Range { default, min, max },
            ))) => {
                let width = default.width.clamp(min.width, max.width);
                let height = default.height.clamp(min.height, max.height);
                Some(Rectangle { width, height })
            }

            _ => None,
        }
    }
}

struct State {
    size: Rectangle,
    stride: usize,
    byte_size: usize,
    frame_time: f32,
    time: f32,
}

// heads-up:
// - it works with `gst-launch-1.0 pipewiresrc target-object=pipewire-video-output ! videoconvert ! audiovideosink`
// - obs-pwvideo ignores padding at the time of writing this comment

fn main() -> Result<(), Box<dyn Error>> {
    pipewire::init();

    let mainloop = MainLoopRc::new(None)?;
    let cx = ContextRc::new(&mainloop, None)?;
    let core = cx.connect_rc(None)?;

    let stream = pipewire::stream::StreamBox::new(&core, env!("CARGO_BIN_NAME"), {
        let mut props = pipewire::properties::PropertiesBox::new();
        props.insert(*pipewire::keys::MEDIA_TYPE, "Video");
        props.insert(*pipewire::keys::MEDIA_CLASS, "Video/Source");
        props.insert(*pipewire::keys::MEDIA_CATEGORY, "Playback");
        props.insert(*pipewire::keys::MEDIA_ROLE, "Camera");
        props
    })?;

    let _listener = stream
        .add_local_listener_with_user_data(Option::<State>::None)
        .param_changed(|stream, state, id, param| {
            // if the state is present, we know the format is fixated
            if let Some(_) = state {
                return;
            }

            let Some(param) = param
                .and_then(|pod| PodDeserializer::deserialize_from::<Value>(pod.as_bytes()).ok())
                .map(|(_, value)| value)
            else {
                return;
            };

            #[allow(nonstandard_style)]
            match id {
                SPA_PARAM_Format if let Value::Object(param) = param => match param.id {
                    SPA_PARAM_Format => {
                        println!("format parameter changed");

                        let mut size: Option<Rectangle> = None;

                        for prop in param.properties {
                            match prop.key {
                                SPA_FORMAT_VIDEO_size
                                    if let Some(rect) = prop.value.get_or_fixate_rect() =>
                                {
                                    size = Some(rect);
                                }

                                _ => {}
                            }
                        }

                        if let Some(size) = size {
                            let stride = (size.width as usize * 4).align_to(256);
                            let byte_size = stride * size.height as usize;

                            *state = Some(State {
                                size,
                                stride,
                                byte_size,
                                frame_time: 1.0 / 60.0,
                                time: 0.0,
                            });

                            stream
                                .update_params(&mut [
                                    Pod::from_bytes(
                                        &PodSerializer::serialize(
                                            Cursor::new(Vec::new()),
                                            &Value::Object(Object {
                                                type_: SPA_TYPE_OBJECT_ParamBuffers,
                                                id: SPA_PARAM_Buffers,
                                                properties: vec![
                                                    Property {
                                                        key: SPA_PARAM_BUFFERS_buffers,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Choice(ChoiceValue::Int(
                                                            Choice(
                                                                ChoiceFlags::empty(),
                                                                ChoiceEnum::Range {
                                                                    default: 8,
                                                                    min: 2,
                                                                    max: 64,
                                                                },
                                                            ),
                                                        )),
                                                    },
                                                    Property {
                                                        key: SPA_PARAM_BUFFERS_blocks,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Int(1),
                                                    },
                                                    Property {
                                                        key: SPA_PARAM_BUFFERS_size,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Int(byte_size as i32),
                                                    },
                                                    Property {
                                                        key: SPA_PARAM_BUFFERS_stride,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Int(stride as i32),
                                                    },
                                                ],
                                            }),
                                        )
                                        .unwrap()
                                        .0
                                        .into_inner(),
                                    )
                                    .unwrap(),
                                    Pod::from_bytes(
                                        &PodSerializer::serialize(
                                            Cursor::new(Vec::new()),
                                            &Value::Object(Object {
                                                type_: SPA_TYPE_OBJECT_Format,
                                                id: SPA_PARAM_EnumFormat,
                                                properties: vec![
                                                    Property {
                                                        key: SPA_FORMAT_mediaType,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Id(Id(SPA_MEDIA_TYPE_video)),
                                                    },
                                                    Property {
                                                        key: SPA_FORMAT_mediaSubtype,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Id(Id(SPA_MEDIA_SUBTYPE_raw)),
                                                    },
                                                    Property {
                                                        key: SPA_FORMAT_VIDEO_format,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Id(Id(SPA_VIDEO_FORMAT_BGRA)),
                                                    },
                                                    Property {
                                                        key: SPA_FORMAT_VIDEO_size,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Rectangle(size),
                                                    },
                                                    Property {
                                                        key: SPA_FORMAT_VIDEO_framerate,
                                                        flags: PropertyFlags::empty(),
                                                        value: Value::Fraction(Fraction {
                                                            num: 60,
                                                            denom: 1,
                                                        }),
                                                    },
                                                ],
                                            }),
                                        )
                                        .unwrap()
                                        .0
                                        .into_inner(),
                                    )
                                    .unwrap(),
                                ])
                                .unwrap();
                        } else {
                            eprintln!("One or more parameter is not included");
                        }
                    }

                    id => eprintln!("Unknown object ID while negotiating format: {id}"),
                },

                _ => {}
            }
        })
        .process(|stream, state| {
            let Some(state) = state else {
                return;
            };

            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };

            let data = &mut buffer.datas_mut()[0];

            match data.type_() {
                DataType::MemPtr => {
                    let content = data.data().unwrap();

                    for (y, row) in content
                        .chunks_exact_mut(state.stride)
                        .take(state.size.height as usize)
                        .enumerate()
                    {
                        for (x, col) in row
                            .chunks_exact_mut(4)
                            .take(state.size.width as usize)
                            .enumerate()
                        {
                            let x = x as f32 / state.size.width as f32;
                            let y = y as f32 / state.size.height as f32;
                            let r = x;
                            let g = y;
                            let b = state.time.fract();
                            let a = 1.0;
                            col[0] = (b * 255.0) as u8;
                            col[1] = (g * 255.0) as u8;
                            col[2] = (r * 255.0) as u8;
                            col[3] = (a * 255.0) as u8;
                        }
                    }

                    let chunk = data.chunk_mut();
                    *chunk.offset_mut() = 0;
                    *chunk.size_mut() = state.byte_size as u32;
                    *chunk.stride_mut() = state.stride as i32;

                    // we assume the sink handle frame pacing here
                    // in real world, both sides should control the frame pacing
                    state.time += state.frame_time;
                }

                _ => {}
            }
        })
        .register()?;

    stream.connect(
        Direction::Output,
        None,
        StreamFlags::empty(), // use qpwgraph to connect manually for now
        &mut [Pod::from_bytes(
            &PodSerializer::serialize(
                Cursor::new(Vec::new()),
                &Value::Object(Object {
                    type_: SPA_TYPE_OBJECT_Format,
                    id: SPA_PARAM_EnumFormat,
                    properties: vec![
                        Property {
                            key: SPA_FORMAT_mediaType,
                            flags: PropertyFlags::empty(),
                            value: Value::Id(Id(SPA_MEDIA_TYPE_video)),
                        },
                        Property {
                            key: SPA_FORMAT_mediaSubtype,
                            flags: PropertyFlags::empty(),
                            value: Value::Id(Id(SPA_MEDIA_SUBTYPE_raw)),
                        },
                        Property {
                            key: SPA_FORMAT_VIDEO_format,
                            flags: PropertyFlags::empty(),
                            value: Value::Id(Id(SPA_VIDEO_FORMAT_BGRA)),
                        },
                        Property {
                            key: SPA_FORMAT_VIDEO_size,
                            flags: PropertyFlags::empty(),
                            value: Value::Choice(ChoiceValue::Rectangle(Choice(
                                ChoiceFlags::empty(),
                                ChoiceEnum::Range {
                                    default: Rectangle {
                                        width: 360,
                                        height: 480,
                                    },
                                    min: Rectangle {
                                        width: 1,
                                        height: 1,
                                    },
                                    max: Rectangle {
                                        width: 4096,
                                        height: 4096,
                                    },
                                },
                            ))),
                        },
                        Property {
                            key: SPA_FORMAT_VIDEO_framerate,
                            flags: PropertyFlags::empty(),
                            value: Value::Fraction(Fraction { num: 60, denom: 1 }),
                        },
                    ],
                }),
            )?
            .0
            .into_inner(),
        )
        .ok_or("failed to create pod from bytes")?],
    )?;

    mainloop.run();
    Ok(())
}

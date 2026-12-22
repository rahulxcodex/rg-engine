#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use glam::Vec2;
    use rg_core::FixedClock;
    use rg_demo::{
        Input, Room,
        presentation::{ViewOptions, room_assets, room_view},
    };
    use rg_render::{RenderError, RenderSettings, SurfaceRenderer, graphics_instance};
    use std::{collections::HashSet, sync::Arc, time::Instant};
    use winit::{
        application::ApplicationHandler,
        dpi::LogicalSize,
        event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent},
        event_loop::{ActiveEventLoop, EventLoop},
        keyboard::{KeyCode, PhysicalKey},
        window::{CursorGrabMode, Window, WindowId},
    };

    pub fn launch() -> Result<(), Box<dyn std::error::Error>> {
        let event_loop = EventLoop::new()?;
        let mut host = Host {
            room: Room::new()?,
            clock: FixedClock::default(),
            window: None,
            surface: None,
            error: None,
            last: Instant::now(),
            keys: HashSet::new(),
            jump: false,
            door: false,
            lift: false,
            captured: false,
            zoom: false,
            smoke: false,
            optic: false,
            low_quality: false,
            look: Vec2::ZERO,
        };
        event_loop.run_app(&mut host)?;
        if let Some(error) = host.error {
            return Err(error.into());
        }
        Ok(())
    }

    struct Host {
        room: Room,
        clock: FixedClock,
        window: Option<Arc<Window>>,
        surface: Option<SurfaceRenderer<'static>>,
        error: Option<String>,
        last: Instant,
        keys: HashSet<KeyCode>,
        jump: bool,
        door: bool,
        lift: bool,
        captured: bool,
        zoom: bool,
        smoke: bool,
        optic: bool,
        low_quality: bool,
        look: Vec2,
    }

    impl Host {
        fn fail(&mut self, events: &ActiveEventLoop, error: impl std::fmt::Display) {
            self.error = Some(error.to_string());
            events.exit();
        }

        fn clear_input(&mut self) {
            self.keys.clear();
            self.jump = false;
            self.door = false;
            self.lift = false;
            self.zoom = false;
        }

        fn capture(&mut self, active: bool) {
            let Some(window) = &self.window else {
                return;
            };
            if active {
                self.captured = window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
                    .is_ok();
            } else {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
                self.captured = false;
                self.clear_input();
            }
            if let Some(window) = &self.window {
                window.set_cursor_visible(!self.captured);
            }
        }

        fn redraw(&mut self) -> Result<(), Box<dyn std::error::Error>> {
            let Some(window) = &self.window else {
                return Ok(());
            };
            let Some(surface) = &mut self.surface else {
                return Ok(());
            };
            let now = Instant::now();
            let step = self.clock.advance(now.duration_since(self.last));
            self.last = now;
            if step.paused {
                self.jump = false;
                self.door = false;
                self.lift = false;
            }
            let pressed = |key| f32::from(self.keys.contains(&key));
            let movement = Vec2::new(
                pressed(KeyCode::KeyD) - pressed(KeyCode::KeyA),
                pressed(KeyCode::KeyW) - pressed(KeyCode::KeyS),
            );
            for _ in 0..step.ticks {
                self.room.tick(Input {
                    movement,
                    yaw: self.look.x,
                    pitch: self.look.y,
                    crouch: self.keys.contains(&KeyCode::KeyC),
                    sprint: self.keys.contains(&KeyCode::ShiftLeft)
                        || self.keys.contains(&KeyCode::ShiftRight),
                    jump: std::mem::take(&mut self.jump),
                    toggle_door: std::mem::take(&mut self.door),
                    toggle_lift: std::mem::take(&mut self.lift),
                })?;
            }
            let size = window.inner_size();
            if size.width == 0 || size.height == 0 {
                return Ok(());
            }
            let (previous, next) = self.room.frames();
            let options = ViewOptions {
                zoom: self.zoom,
                optic: self.optic,
                smoke: self.smoke,
                immediate_look: Some(self.look),
            };
            let previous = room_view(previous, size.width, size.height, options)?;
            let current = room_view(next, size.width, size.height, options)?;
            match surface.render(
                size.width,
                size.height,
                Some(&previous),
                &current,
                step.alpha,
            ) {
                Ok(_) => {}
                Err(RenderError::DeviceLost) => {
                    let mut recovered = false;
                    let mut last_err = None;
                    for _ in 0..3 {
                        match pollster::block_on(surface.recover()) {
                            Ok(()) => {
                                recovered = true;
                                break;
                            }
                            Err(err) => last_err = Some(err),
                        }
                    }
                    if !recovered {
                        return Err(last_err
                            .unwrap_or(RenderError::DeviceLost)
                            .into());
                    }
                }
                Err(error) => return Err(error.into()),
            }
            Ok(())
        }
    }

    impl ApplicationHandler for Host {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            if self.window.is_some() {
                return;
            }
            let result = (|| -> Result<_, Box<dyn std::error::Error>> {
                let attributes = Window::default_attributes()
                    .with_title("RG Engine · Reference Room")
                    .with_inner_size(LogicalSize::new(1100, 675));
                let window = Arc::new(events.create_window(attributes)?);
                let instance = graphics_instance();
                let target = window.clone();
                let create_surface =
                    move |instance: &wgpu::Instance| instance.create_surface(target.clone());
                let renderer = pollster::block_on(SurfaceRenderer::new(
                    instance,
                    create_surface,
                    Arc::new(room_assets()?),
                    RenderSettings::default(),
                ))?;
                Ok((window, renderer))
            })();
            match result {
                Ok((window, renderer)) => {
                    self.window = Some(window);
                    self.surface = Some(renderer);
                    self.last = Instant::now();
                }
                Err(error) => self.fail(events, error),
            }
        }

        fn suspended(&mut self, _: &ActiveEventLoop) {
            self.surface = None;
            self.window = None;
            self.clear_input();
            self.captured = false;
        }

        fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            match event {
                WindowEvent::CloseRequested => events.exit(),
                WindowEvent::Focused(false) => self.capture(false),
                WindowEvent::MouseInput {
                    state: ElementState::Pressed,
                    button: MouseButton::Left,
                    ..
                } => self.capture(true),
                WindowEvent::MouseInput {
                    state,
                    button: MouseButton::Right,
                    ..
                } => self.zoom = state == ElementState::Pressed,
                WindowEvent::KeyboardInput { event, .. } => {
                    let PhysicalKey::Code(key) = event.physical_key else {
                        return;
                    };
                    if event.state == ElementState::Released {
                        self.keys.remove(&key);
                        return;
                    }
                    self.keys.insert(key);
                    if event.repeat {
                        return;
                    }
                    match key {
                        KeyCode::Escape => self.capture(false),
                        KeyCode::Space => self.jump = true,
                        KeyCode::KeyE => self.door = true,
                        KeyCode::KeyL => self.lift = true,
                        KeyCode::KeyF => self.smoke ^= true,
                        KeyCode::KeyV => self.optic ^= true,
                        KeyCode::KeyQ => {
                            self.low_quality ^= true;
                            let settings = if self.low_quality {
                                RenderSettings {
                                    render_scale: 0.55,
                                    shadow_size: 512,
                                    ..Default::default()
                                }
                            } else {
                                RenderSettings::default()
                            };
                            if let Some(surface) = &mut self.surface
                                && let Err(error) = surface.set_settings(settings)
                            {
                                self.fail(events, error);
                            }
                        }
                        _ => {}
                    }
                }
                WindowEvent::RedrawRequested => {
                    if let Err(error) = self.redraw() {
                        self.fail(events, error);
                    }
                }
                _ => {}
            }
        }

        fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
            if !self.captured {
                return;
            }
            if let DeviceEvent::MouseMotion { delta: (x, y) } = event {
                self.look.x = (self.look.x - x as f32 * 0.0024) % std::f32::consts::TAU;
                self.look.y = (self.look.y - y as f32 * 0.0024).clamp(-1.49, 1.49);
            }
        }

        fn about_to_wait(&mut self, _: &ActiveEventLoop) {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    desktop::launch()
}

#[cfg(target_arch = "wasm32")]
fn main() {}

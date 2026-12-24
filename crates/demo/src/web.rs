use crate::{
    Input, PendingPresses, Room,
    presentation::{ViewOptions, room_assets, room_view},
};
use glam::Vec2;
use rg_core::FixedClock;
use rg_render::{
    AuthorizedView, FrameStats, ReadbackTarget, RenderError, RenderSettings, Renderer,
    SurfaceRenderer, graphics_instance, request_device,
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use wasm_bindgen::prelude::*;

const CROUCH: u32 = 2;
const SPRINT: u32 = 4;
const ZOOM: u32 = 32;
const SMOKE: u32 = 64;
const OPTIC: u32 = 128;

#[wasm_bindgen]
pub struct WebRoom {
    room: Room,
    graphics: BrowserGraphics,
    clock: FixedClock,
    pending_presses: PendingPresses,
}

#[wasm_bindgen]
impl WebRoom {
    pub async fn create(
        canvas: web_sys::HtmlCanvasElement,
        readback: bool,
    ) -> Result<WebRoom, JsValue> {
        let instance = graphics_instance();
        let assets = Arc::new(room_assets().map_err(js_error)?);
        let settings = RenderSettings::default();
        let graphics = if readback {
            let (_, device, queue) = request_device(&instance, None, false)
                .await
                .map_err(js_error)?;
            let renderer = Renderer::new(device, queue, ReadbackTarget::FORMAT, assets, settings)
                .await
                .map_err(js_error)?;
            BrowserGraphics::Readback(Box::new(BrowserReadback {
                renderer,
                target: None,
                image: Default::default(),
            }))
        } else {
            let create_surface = move |instance: &wgpu::Instance| {
                instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            };
            let renderer = SurfaceRenderer::new(instance, create_surface, assets, settings)
                .await
                .map_err(js_error)?;
            BrowserGraphics::Surface(Box::new(renderer))
        };
        Ok(Self {
            room: Room::new().map_err(js_error)?,
            graphics,
            clock: FixedClock::default(),
            pending_presses: PendingPresses::default(),
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        delta_ms: f64,
        width: u32,
        height: u32,
        strafe: f32,
        forward: f32,
        yaw: f32,
        pitch: f32,
        mask: u32,
        presses: &[u8],
    ) -> Result<u32, JsValue> {
        if !delta_ms.is_finite()
            || delta_ms < 0.0
            || !yaw.is_finite()
            || !pitch.is_finite()
            || !strafe.is_finite()
            || !forward.is_finite()
        {
            return Err(JsValue::from_str("Invalid frame input"));
        }
        self.pending_presses.enqueue(
            presses
                .try_into()
                .map_err(|_| JsValue::from_str("Expected jump, door and lift press counts"))?,
        );
        let advance = self
            .clock
            .advance(Duration::from_secs_f64(delta_ms.min(1000.0) / 1000.0));
        if advance.paused {
            self.clear_presses();
        }
        for _ in 0..advance.ticks {
            let [jump, door, lift] = self.pending_presses.take_tick();
            self.room
                .tick(Input {
                    movement: Vec2::new(strafe, forward),
                    yaw,
                    pitch,
                    crouch: mask & CROUCH != 0,
                    sprint: mask & SPRINT != 0,
                    jump,
                    toggle_door: door,
                    toggle_lift: lift,
                })
                .map_err(js_error)?;
        }
        if width == 0 || height == 0 {
            return Ok(0);
        }
        let (previous, current) = self.room.frames();
        let options = ViewOptions {
            zoom: mask & ZOOM != 0,
            optic: mask & OPTIC != 0,
            smoke: mask & SMOKE != 0,
            immediate_look: Some(Vec2::new(yaw, pitch.clamp(-1.52, 1.52))),
        };
        let previous = room_view(previous, width, height, options).map_err(js_error)?;
        let current = room_view(current, width, height, options).map_err(js_error)?;
        let stats = self
            .graphics
            .render(width, height, &previous, &current, advance.alpha)
            .map_err(js_error)?;
        Ok(stats.map_or(0, |s| s.visible as u32))
    }

    pub fn clear_presses(&mut self) {
        self.pending_presses.clear();
    }

    pub fn set_low_quality(&mut self, enabled: bool) -> Result<(), JsValue> {
        let settings = if enabled {
            RenderSettings {
                render_scale: 0.55,
                shadow_size: 512,
                bloom: 0.0,
                ..Default::default()
            }
        } else {
            RenderSettings::default()
        };
        match &mut self.graphics {
            BrowserGraphics::Surface(s) => s.set_settings(settings),
            BrowserGraphics::Readback(r) => r.renderer.set_settings(settings),
        }
        .map_err(js_error)
    }

    pub async fn recover(&mut self) -> Result<(), JsValue> {
        match &mut self.graphics {
            BrowserGraphics::Surface(s) => s.recover().await,
            BrowserGraphics::Readback(r) => r.recover().await,
        }
        .map_err(js_error)
    }

    pub fn take_pixels(&mut self, width: u32, height: u32) -> wasm_bindgen::Clamped<Vec<u8>> {
        let BrowserGraphics::Readback(readback) = &mut self.graphics else {
            return wasm_bindgen::Clamped(Vec::new());
        };
        let mut image = readback.image.lock().unwrap();
        match std::mem::take(&mut *image) {
            Pixels::Ready(pixels) => {
                // A rotation can preserve the pixel count while changing row stride.
                let matches = readback.target.as_ref().is_some_and(|target| {
                    let output = target.output();
                    (output.width, output.height) == (width, height)
                });
                wasm_bindgen::Clamped(if matches { pixels } else { Vec::new() })
            }
            waiting => {
                *image = waiting;
                wasm_bindgen::Clamped(Vec::new())
            }
        }
    }

    pub fn checkpoint(&self) -> bool {
        self.room.frames().1.checkpoint
    }
    pub fn tick(&self) -> u32 {
        self.room.frames().1.tick as u32
    }
}

enum BrowserGraphics {
    Surface(Box<SurfaceRenderer<'static>>),
    Readback(Box<BrowserReadback>),
}

impl BrowserGraphics {
    fn render(
        &mut self,
        width: u32,
        height: u32,
        previous: &AuthorizedView,
        current: &AuthorizedView,
        alpha: f32,
    ) -> Result<Option<FrameStats>, RenderError> {
        match self {
            Self::Surface(surface) => surface.render(width, height, Some(previous), current, alpha),
            Self::Readback(readback) => readback.render(width, height, previous, current, alpha),
        }
    }
}

#[derive(Default)]
enum Pixels {
    #[default]
    Idle,
    Waiting,
    Ready(Vec<u8>),
    Failed,
}

struct BrowserReadback {
    renderer: Renderer,
    target: Option<ReadbackTarget>,
    image: Arc<Mutex<Pixels>>,
}

impl BrowserReadback {
    fn render(
        &mut self,
        width: u32,
        height: u32,
        previous: &AuthorizedView,
        current: &AuthorizedView,
        alpha: f32,
    ) -> Result<Option<FrameStats>, RenderError> {
        if self.renderer.device_lost() {
            return Err(RenderError::DeviceLost);
        }
        match &*self.image.lock().unwrap() {
            Pixels::Waiting | Pixels::Ready(_) => return Ok(None),
            Pixels::Failed => return Err(RenderError::Surface("WebGPU readback failed".into())),
            Pixels::Idle => {}
        }
        if self.target.as_ref().is_none_or(|t| {
            let output = t.output();
            (output.width, output.height) != (width, height)
        }) {
            self.target = Some(ReadbackTarget::new(self.renderer.device(), width, height)?);
        }
        let target = self.target.as_ref().unwrap();
        let stats = self
            .renderer
            .render(target.output(), Some(previous), current, alpha)?;
        *self.image.lock().unwrap() = Pixels::Waiting;
        let image = self.image.clone();
        target.read(
            self.renderer.device(),
            self.renderer.queue(),
            move |result| {
                *image.lock().unwrap() = result.map(Pixels::Ready).unwrap_or(Pixels::Failed);
            },
        );
        Ok(Some(stats))
    }

    async fn recover(&mut self) -> Result<(), RenderError> {
        let (_, device, queue) = request_device(&graphics_instance(), None, false).await?;
        self.renderer = self
            .renderer
            .rebuild(device, queue, ReadbackTarget::FORMAT)
            .await?;
        self.target = None;
        self.image = Default::default();
        Ok(())
    }
}

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

use crate::{
    AuthorizedView, FrameStats, Output, RenderAssets, RenderError, RenderSettings, Renderer,
    request_device,
};
use std::sync::Arc;

/// Owns swap-chain configuration along with a renderer. The host retains the world and
/// supplies the newest authorized view after a successful recovery.
pub struct SurfaceRenderer<'a> {
    instance: wgpu::Instance,
    surface: wgpu::Surface<'a>,
    create_surface: Box<SurfaceFactory<'a>>,
    renderer: Renderer,
    config: wgpu::SurfaceConfiguration,
    size: Option<(u32, u32)>,
}

type SurfaceFactory<'a> =
    dyn Fn(&wgpu::Instance) -> Result<wgpu::Surface<'a>, wgpu::CreateSurfaceError> + 'a;

impl<'a> SurfaceRenderer<'a> {
    pub async fn new(
        instance: wgpu::Instance,
        create_surface: impl Fn(&wgpu::Instance) -> Result<wgpu::Surface<'a>, wgpu::CreateSurfaceError>
        + 'a,
        assets: Arc<RenderAssets>,
        settings: RenderSettings,
    ) -> Result<Self, RenderError> {
        let surface = create_surface(&instance).map_err(|e| RenderError::Surface(e.to_string()))?;
        let (adapter, device, queue) = request_device(&instance, Some(&surface), false).await?;
        let config = configuration(&surface, &adapter)?;
        let renderer = Renderer::new(device, queue, config.format, assets, settings).await?;
        Ok(Self {
            instance,
            surface,
            renderer,
            config,
            size: None,
            create_surface: Box::new(create_surface),
        })
    }

    pub async fn recover(&mut self) -> Result<(), RenderError> {
        let surface = (self.create_surface)(&self.instance)
            .map_err(|e| RenderError::Surface(e.to_string()))?;
        let (adapter, device, queue) =
            request_device(&self.instance, Some(&surface), false).await?;
        let config = configuration(&surface, &adapter)?;
        let renderer = self.renderer.rebuild(device, queue, config.format).await?;
        self.renderer = renderer;
        self.surface = surface;
        self.config = config;
        self.size = None;
        Ok(())
    }

    pub fn set_settings(&mut self, settings: RenderSettings) -> Result<(), RenderError> {
        self.renderer.set_settings(settings)
    }

    pub fn render(
        &mut self,
        width: u32,
        height: u32,
        previous: Option<&AuthorizedView>,
        current: &AuthorizedView,
        alpha: f32,
    ) -> Result<Option<FrameStats>, RenderError> {
        if self.renderer.device_lost() {
            return Err(RenderError::DeviceLost);
        }
        if width == 0 || height == 0 {
            self.size = None;
            return Ok(None);
        }
        if self.renderer.frame_pending() {
            return Ok(None);
        }
        let limit = self.renderer.device().limits().max_texture_dimension_2d;
        if width > limit || height > limit {
            return Err(RenderError::Invalid(
                "surface exceeds the device size limit",
            ));
        }
        if self.size != Some((width, height)) {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(self.renderer.device(), &self.config);
            self.size = Some((width, height));
        }
        use wgpu::CurrentSurfaceTexture as Acquired;
        let mut frame = self.surface.get_current_texture();
        if matches!(frame, Acquired::Outdated) {
            self.surface.configure(self.renderer.device(), &self.config);
            frame = self.surface.get_current_texture();
        }
        let frame = match frame {
            Acquired::Success(frame) => frame,
            Acquired::Suboptimal(frame) => {
                self.size = None;
                frame
            }
            Acquired::Timeout | Acquired::Occluded | Acquired::Outdated => return Ok(None),
            Acquired::Lost => return Err(RenderError::DeviceLost),
            Acquired::Validation => {
                return Err(RenderError::Surface("surface validation failed".into()));
            }
        };
        let view = frame.texture.create_view(&Default::default());
        let stats = self.renderer.render(
            Output {
                view: &view,
                width,
                height,
            },
            previous,
            current,
            alpha,
        )?;
        frame.present();
        Ok(Some(stats))
    }
}

fn configuration(
    surface: &wgpu::Surface<'_>,
    adapter: &wgpu::Adapter,
) -> Result<wgpu::SurfaceConfiguration, RenderError> {
    let mut config = surface.get_default_config(adapter, 1, 1).ok_or_else(|| {
        RenderError::Surface("the selected adapter cannot present to this surface".into())
    })?;
    let caps = surface.get_capabilities(adapter);
    if let Some(format) = caps.formats.iter().find(|format| format.is_srgb()) {
        config.format = *format;
    }
    if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
        config.alpha_mode = wgpu::CompositeAlphaMode::Opaque;
    }
    Ok(config)
}

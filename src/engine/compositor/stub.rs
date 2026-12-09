//! Stub del compositor GPU para plataformas sin implementación Metal.

#![cfg(not(target_os = "macos"))]

use super::{SourceFrame, Target};
use crate::config::{ChatHighlight, ChatMessage, ChatOverlayStyle, Countdown, Scene, TwitchAlert};
use crate::engine::gpu::Renderer;
use crate::engine::sys::PixelBuffer;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

/// Una capa ya resuelta (stub sin backend GPU).
#[derive(Clone, Default)]
pub struct Layer;

/// Recursos compartidos de GPU (stub).
#[derive(Clone, Default)]
pub struct MetalResources;

impl MetalResources {
    pub fn prepare() -> Option<Self> {
        Some(Self)
    }
}

/// Envío a GPU pendiente de completar (stub).
pub struct PendingRender;

/// Capas que sólo van a Twitch, para ponerlas encima del frame común (stub).
pub struct TwitchLayers {
    pub layers: Vec<Layer>,
    /// Es una prueba del editor: sólo para el preview.
    pub preview_only: bool,
}

pub struct Compositor {
    canvas: (u32, u32),
    /// Tamaño nativo de cada fuente (según el último frame o recurso cargado).
    pub native_sizes: HashMap<u64, (f32, f32)>,
    /// Dónde queda la tarjeta de ese mensaje en el lienzo (x, y, ancho, alto), ya reposada.
    pub chat_rect: Option<(f32, f32, f32, f32)>,
}

impl Compositor {
    pub fn new(_metal: MetalResources) -> Self {
        Self {
            canvas: (0, 0),
            native_sizes: HashMap::new(),
            chat_rect: None,
        }
    }

    pub fn renderer(&self) -> Renderer {
        Renderer::Pending
    }

    pub fn set_canvas(&mut self, width: u32, height: u32) {
        self.canvas = (width, height);
    }

    pub fn release_unused_pools(&mut self, _program: bool, _preview: bool) {}

    pub fn finish_transition(&self) {}

    pub fn share_images(&mut self, _other: &Compositor) {}

    pub fn clear_images(&self) {}

    pub fn retain_sources(&mut self, _keep: &HashMap<u64, bool>, _chat: Option<Arc<ChatHighlight>>) {}

    pub fn take_sizes_changed(&mut self) -> bool {
        false
    }

    #[cfg(test)]
    pub fn compose(&mut self, scene: &Scene, frame_for: impl FnMut(usize) -> Option<SourceFrame>) -> Vec<Layer> {
        self.compose_at(scene, crate::config::now_ms(), frame_for)
    }

    pub fn compose_at(
        &mut self,
        _scene: &Scene,
        _now_ms: u64,
        _frame_for: impl FnMut(usize) -> Option<SourceFrame>,
    ) -> Vec<Layer> {
        Vec::new()
    }

    pub fn waiting_for_images(&self) -> bool {
        false
    }

    pub fn has_fresh_images(&self) -> bool {
        false
    }

    pub fn set_clock(&mut self, _tick: Instant) {}

    pub fn animating(&self) -> bool {
        false
    }

    pub fn update_feeds(&mut self, _messages: &Arc<Vec<ChatMessage>>, _live: bool) -> bool {
        false
    }

    pub fn needs_chat_settle(&self) -> bool {
        false
    }

    pub fn set_twitch_alert(&mut self, _alert: Option<Arc<TwitchAlert>>) {}

    pub fn take_twitch_layers(&mut self) -> Option<TwitchLayers> {
        None
    }

    pub fn shows_twitch_alert(&self) -> bool {
        false
    }

    pub fn render(&mut self, _layers: &[Layer], _target: Target) -> Option<PixelBuffer> {
        None
    }

    pub fn render_frame(
        &mut self,
        _layers: &[Layer],
        _target: Target,
        _preview_size: Option<(u32, u32)>,
    ) -> Option<(PixelBuffer, Option<PixelBuffer>)> {
        None
    }

    pub fn submit_frame(
        &mut self,
        _layers: &[Layer],
        _target: Target,
        _preview_size: Option<(u32, u32)>,
    ) -> Option<PendingRender> {
        None
    }

    #[cfg(test)]
    pub fn render_transition(
        &mut self,
        _first: &[Layer],
        _second: Option<&[Layer]>,
        _opacity: f32,
        _target: Target,
        _preview_size: Option<(u32, u32)>,
    ) -> Option<(PixelBuffer, Option<PixelBuffer>)> {
        None
    }

    pub fn submit_transition(
        &mut self,
        _first: &[Layer],
        _second: Option<&[Layer]>,
        _opacity: f32,
        _target: Target,
        _preview_size: Option<(u32, u32)>,
    ) -> Option<PendingRender> {
        None
    }

    pub fn complete_render(&mut self, _pending: PendingRender) -> Option<(PixelBuffer, Option<PixelBuffer>)> {
        None
    }

    pub fn full_layer(&self, _frame: PixelBuffer, _opacity: f32) -> Layer {
        Layer
    }

    pub fn render_preview_from_output(&mut self, _output: &PixelBuffer, _pw: u32, _ph: u32) -> Option<PixelBuffer> {
        None
    }
}

pub fn image_size(_path: &str) -> Option<(f32, f32)> {
    None
}

pub fn chat_size(_chat: &ChatHighlight, _style: &ChatOverlayStyle, _max_width: f32) -> Option<(f32, f32)> {
    None
}

pub fn countdown_size(_countdown: &Countdown) -> Option<(f32, f32)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_compositor_reports_pending_and_returns_none() {
        let metal = MetalResources::prepare().expect("stub resources");
        let mut comp = Compositor::new(metal);
        assert_eq!(comp.renderer(), Renderer::Pending);
        comp.set_canvas(1920, 1080);
        let scene = Scene::new("Test");
        let layers = comp.compose(&scene, |_| None);
        assert!(layers.is_empty());
        assert!(comp.render(&layers, Target::Program).is_none());
        assert!(comp.submit_frame(&layers, Target::Program, None).is_none());
        assert!(comp.take_twitch_layers().is_none());
        assert!(!comp.shows_twitch_alert());
        assert!(image_size("missing.png").is_none());
    }
}

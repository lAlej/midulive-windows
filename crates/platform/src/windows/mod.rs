//! Implementación y stubs de la capa de plataforma para Windows.
//!
//! En Fase 1 estos módulos exponen la superficie pública mínima segura que
//! consume `src/` sin introducir código `unsafe`, permitiendo compilar y probar
//! la aplicación en Windows antes de integrar las APIs nativas (DXGI, WASAPI,
//! Win32 hooks, etc.).

pub mod cg;
pub mod cv;
pub mod input;
pub mod process;

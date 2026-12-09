# Plan de Port a Windows — Midulive

Este documento recoge el análisis de viabilidad, arquitectura objetivo, problemas técnicos y plan por fases para llevar **Midulive** (originalmente exclusivo de macOS / Apple Silicon) a **Windows 10/11**, manteniendo su filosofía: **nativo, ligero, en Rust y sin Electron, Chromium embebido ni `ffmpeg`**.

---

## 1. Qué se puede reutilizar (~60 % del proyecto)

Gran parte de la lógica de negocio, red, interfaz y procesamiento de audio ya está escrita en Rust portable y requiere pocos cambios:

| Bloque | Archivos principales | Volumen aprox. | Estado para Windows |
| :--- | :--- | :--- | :--- |
| **Interfaz gráfica (GPUI)** | `src/ui/` + `vendor/gpui-pre/` | ~14 000 líneas | Reutilizable. `gpui-pre` ya soporta Windows con DirectX 11. Requiere adaptar el preview (`paint_surface`), atajos (`⌘` → `Ctrl`) y pequeños hooks nativos. |
| **Streaming y grabación** | `src/engine/rtmp.rs`, `flv.rs`, `output.rs`, `recorder.rs`, `enhanced.rs` | ~5 500 líneas | Rust puro (sin `ffmpeg`). Solo requiere reemplazar `rustix::fs::statvfs` y referencias menores a tipos de vídeo. |
| **Twitch y YouTube** | `src/twitch/`, `src/youtube/` | ~3 400 líneas | Rust puro (`rustls`, OAuth, Helix, Data API, chat). |
| **Mezclador y DSP de audio** | `src/engine/voice.rs`, mayor parte de `src/engine/audio.rs` | ~1 500 líneas | Portable. Solo hay que abstraer el codificador AAC (AudioToolbox). |
| **Configuración, i18n e importador** | `src/config.rs`, `src/i18n.rs`, `src/obs_import.rs`, `src/logging.rs` | ~4 300 líneas | Casi portable. Ajustar permisos POSIX, detección de idioma, rutas y lectura de monitores/assets. |

---

## 2. Qué requiere implementación nativa en Windows (~40 %)

Todo el pipeline multimedia actual depende de frameworks exclusivos de Apple. Para mantener el mismo rendimiento y peso reducido en Windows, se sustituye el bloque `objc2-*` principalmente por el crate oficial **`windows`** de Microsoft más **`WebView2`**:

| Subsistema | Hoy (macOS) | Equivalente en Windows | Complejidad |
| :--- | :--- | :--- | :--- |
| **Compositor GPU** (`src/engine/compositor.rs`) | Metal + shaders MSL directos a `IOSurface` NV12 | Direct3D 11 + shaders HLSL sobre texturas D3D11/NV12 (o `wgpu`) | **Muy alta** |
| **Captura pantalla / ventana / audio sistema** (`src/engine/devices.rs`) | ScreenCaptureKit | Windows Graphics Capture (WGC) + WASAPI Loopback | **Alta** |
| **Cámaras y micrófonos** (`src/engine/devices.rs`) | AVFoundation | Media Foundation (cámaras) + WASAPI (micrófonos) | **Alta** |
| **Codificación H.264 / HEVC** (`src/engine/video_encoder.rs`) | VideoToolbox | Media Foundation MFT (NVENC / AMF / QuickSync) + fallback software | **Muy alta** |
| **Codificación AAC** (`src/engine/audio.rs`) | AudioToolbox | Media Foundation AAC Encoder MFT (o `fdk-aac`) | **Media** |
| **Decodificación de vídeo** (`src/engine/media.rs`) | `AVAssetReader` | Media Foundation Source Reader (DXVA / D3D11) | **Media-Alta** |
| **Fuente de navegador** (`src/engine/browser.rs`) | `WKWebView` offscreen | WebView2 (`webview2-com`, usa Edge del sistema) | **Alta** |
| **Quitar fondo de cámara** (`src/engine/segment.rs`) | Apple Vision (Neural Engine) | **Dependencia externa obligatoria**: ONNX Runtime (`ort`) + DirectML + modelo (ej. MediaPipe Selfie / MODNet), o feature opcional | **Alta** |
| **Texto y overlays** (`src/engine/compositor.rs`) | CoreGraphics / CoreText / CoreImage | DirectWrite + Direct2D (o `cosmic-text` + `tiny-skia` multiplataforma) | **Media** |
| **Telemetría GPU / energía** (`src/engine/gpu.rs`) | IOKit (`IOAccelerator`) + `NSProcessInfo` | DXGI + PDH / `GetSystemPowerStatus` | **Baja-Media** |
| **Input global y build** (`src/ui/main_view.rs`, `build.rs`) | `MouseButtonHook`, `Info.plist`, `dispatch2`, `rustix` | `SetWindowsHookEx` / Raw Input, `build.rs` condicional | **Baja** |

---

## 3. Problemas técnicos y cuellos de botella

1. **Preview en GPUI (`paint_surface`) exclusivo de macOS/iOS**
   - `src/ui/main_view.rs` dibuja el preview con `window.paint_surface(...)`.
   - En `vendor/gpui-pre/src/window.rs`, `paint_surface` está bajo `#[cfg(any(target_os = "macos", target_os = "ios"))]` y recibe `CFRetained<CVPixelBuffer>`.
   - **Mitigación**: en Fase 1 usar placeholder; en Fase 2 usar `RenderImage` (copia reescalada a CPU); en Fase 3 parchar `vendor/gpui-pre` para aceptar texturas D3D11 compartidas (*zero-copy*).

2. **Fuga de abstracción hacia el crate principal (`src/`)**
   - Aunque `crates/platform` aísla el código `unsafe` (`#![forbid(unsafe_code)]` en `src/main.rs`), el crate principal importa directamente `objc2`, `objc2_metal`, `objc2_core_video`, `objc2_core_graphics`, `objc2_foundation`, `dispatch2`, `rustix` y `std::os::unix`.
   - Además, `build.rs` pasa argumentos de linker exclusivos de macOS (`-Wl,-sectcreate,__TEXT,__info_plist,...`) sin `cfg`.
   - **Mitigación**: aislar todas las dependencias específicas de SO detrás de `#[cfg(target_os = "...")]` y tipos/traits agnósticos antes de escribir el backend de Windows.

3. **Fragmentación de hardware en Windows**
   - A diferencia de Apple Silicon (stack único Metal + IOSurface + VideoToolbox), en Windows conviven GPUs NVIDIA, AMD e Intel, monitores con DPIs heterogéneos y portátiles con GPU híbrida (iGPU + dGPU) donde compartir texturas D3D11 entre adaptadores requiere gestión explícita.
   - Los MFT de Media Foundation varían en comportamiento según el driver de vídeo instalado (control de tasa CBR/VBR, latencia, keyframes forzados).

4. **Ausencia de API nativa equivalente a Apple Vision**
   - Windows no incluye una API de segmentación de personas en tiempo real usable en cualquier GPU sin dependencias externas. Requiere integrar ONNX Runtime + DirectML o dejar la función deshabilitada/opcional en las primeras versiones.

---

## 4. Separación por fases

### Fase 1 — Desacoplar y compilar la UI en Windows (Stubs)
**Objetivo**: que `midulive-windows` compile en Windows 10/11 sin errores, pase los tests portables y abra la interfaz gráfica completa usando un backend *stub* (sin romper la compilación en macOS).

* Dependencias condicionales en `Cargo.toml`, `crates/platform/Cargo.toml` y `build.rs`.
* Eliminación de usos directos de `std::os::unix`, `rustix`, `dispatch2` y `objc2-*` en módulos portables.
* Reorganización de `crates/platform` en `macos/` y `windows/` (stubs seguros).
* Tipos agnósticos de frame (`VideoFrame` / `PixelBuffer` opaco) y desacoplamiento del motor (`compositor`, `devices`, `video_encoder`, `audio`, `media`, `browser`, `segment`, `gpu`, `core`).
* Preview stub/placeholder en `src/ui/main_view.rs`.

### Fase 2 — MVP funcional en Windows
**Objetivo**: capturar pantalla/cámara/audio, componer una escena básica, ver el preview y emitir por RTMP o grabar en MP4.

* Compositor GPU en Direct3D 11 + shaders HLSL (NV12/BGRA).
* Captura de pantalla/ventanas con WGC y audio (sistema + micrófono) con WASAPI.
* Captura de cámaras con Media Foundation.
* Codificador H.264 por hardware (Media Foundation MFT) y AAC (Media Foundation AAC MFT).
* Preview funcional vía `RenderImage`.
* Renderizado básico de texto/imágenes (Direct2D/DirectWrite o `cosmic-text` + `tiny-skia`).

### Fase 3 — Paridad completa y optimización
**Objetivo**: igualar el rendimiento y funcionalidades avanzadas de la versión de macOS.

* Parchar `vendor/gpui-pre` para preview *zero-copy* con texturas D3D11 compartidas.
* Fuentes de navegador offscreen con WebView2 (`webview2-com`).
* Decodificación de archivos de vídeo con Media Foundation Source Reader (DXVA).
* Borrado de fondo de cámara con ONNX Runtime (`ort`) + DirectML.
* Telemetría real de GPU/energía (DXGI/PDH), input global (Raw Input / hooks), instalador/empaquetado de Windows y pruebas de estabilidad en directos largos.

---

## 5. Tickets de la Fase 1

Los tickets están en `tickets/` siguiendo el formato del flujo `/ticket`:

| ID | Título | Prioridad | Depende de |
| :--- | :--- | :--- | :--- |
| `T-001` | Configurar compilación condicional en Cargo.toml y build.rs | alta | — |
| `T-002` | Aislar utilidades OS-específicas fuera del motor | alta | `T-001` |
| `T-003` | Estructurar crates/platform por SO y añadir stubs de Windows | alta | `T-001` |
| `T-004` | Abstraer tipos de frame en sys.rs y capture.rs | alta | `T-003` |
| `T-005` | Desacoplar captura, AAC, media, navegador y segmentación | alta | `T-004` |
| `T-006` | Desacoplar compositor GPU, video_encoder, gpu y enhanced | alta | `T-004` |
| `T-007` | Adaptar core.rs, selftest.rs y la UI para compilar en Windows | alta | `T-002`, `T-005`, `T-006` |
| `T-008` | Verificar compilación, tests base y arranque de UI en Windows | alta | `T-007` |

> **Paralelismo sugerido**: tras cerrar `T-001`, se pueden trabajar en paralelo `T-002` y `T-003`. Tras cerrar `T-004`, se pueden trabajar en paralelo `T-005` y `T-006`.

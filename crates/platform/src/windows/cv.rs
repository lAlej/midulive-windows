//! Buffers de píxeles en memoria para Windows (stubs seguros de Fase 1).
//!
//! Emula la interfaz pública de `platform::cv` sobre un `Arc<Vec<u8>>` en
//! memoria principal para que `is_black`, `FrameSlot` y `MaskedSlot` funcionen
//! sin dependencias de `objc2` ni `CoreVideo`.

use std::sync::Arc;

/// Código FourCC de formato 32-bit BGRA (equivalente a `kCVPixelFormatType_32BGRA`).
pub const PIXEL_FORMAT_BGRA: u32 = u32::from_be_bytes(*b"BGRA");

/// Buffer de píxeles con conteo de referencias, compartible entre hilos.
#[derive(Clone, Debug)]
pub struct PixelBuffer {
    data: Arc<Vec<u8>>,
    width: usize,
    height: usize,
    stride: usize,
    pixel_format: u32,
    planar: bool,
    bt601: bool,
    p3: bool,
}

impl PartialEq for PixelBuffer {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.data, &other.data)
    }
}

impl Eq for PixelBuffer {}

impl PixelBuffer {
    /// Crea un buffer BGRA en memoria a partir de `data`.
    ///
    /// Devuelve `None` si el tamaño de `data` es menor que `width * height * 4`
    /// o si las dimensiones provocan desbordamiento. Si `data` contiene bytes
    /// sobrantes, se trunca a `width * height * 4`.
    pub fn from_bgra(width: usize, height: usize, mut data: Vec<u8>) -> Option<Self> {
        let stride = width.checked_mul(4)?;
        let required = stride.checked_mul(height)?;
        if data.len() < required {
            return None;
        }
        data.truncate(required);
        Some(Self {
            data: Arc::new(data),
            width,
            height,
            stride,
            pixel_format: PIXEL_FORMAT_BGRA,
            planar: false,
            bt601: false,
            p3: false,
        })
    }

    /// Ancho del buffer en píxeles.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Alto del buffer en píxeles.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Formato de píxel (FourCC).
    pub fn pixel_format(&self) -> u32 {
        self.pixel_format
    }

    /// Indica si el buffer es planar (como NV12).
    pub fn is_planar(&self) -> bool {
        self.planar
    }

    /// Indica si el buffer almacena píxeles BGRA de 32 bits no planares.
    pub fn is_bgra(&self) -> bool {
        !self.planar && self.pixel_format == PIXEL_FORMAT_BGRA
    }

    /// Indica si el buffer declara matriz de color BT.601.
    pub fn is_bt601(&self) -> bool {
        self.bt601
    }

    /// Indica si el buffer declara primarios Display P3.
    pub fn is_p3(&self) -> bool {
        self.p3
    }

    /// Bloquea la memoria para lectura.
    pub fn lock_read(&self) -> Option<ReadLock<'_>> {
        Some(ReadLock { buf: self })
    }
}

/// Plano de un buffer bloqueado: `data` cubre `stride * height` bytes.
pub struct Plane<'a> {
    pub data: &'a [u8],
    pub stride: usize,
    pub width: usize,
    pub height: usize,
}

impl Plane<'_> {
    /// Los primeros `len` bytes de la fila `y` (menos si no caben).
    pub fn row(&self, y: usize, len: usize) -> &[u8] {
        let start = y.saturating_mul(self.stride).min(self.data.len());
        let end = start.saturating_add(len.min(self.stride)).min(self.data.len());
        &self.data[start..end]
    }
}

/// Plano de un buffer bloqueado para escritura: `data` cubre `stride * height` bytes.
pub struct PlaneMut<'a> {
    pub data: &'a mut [u8],
    pub stride: usize,
    pub width: usize,
    pub height: usize,
}

/// Memoria de un buffer bloqueada para lectura.
pub struct ReadLock<'a> {
    buf: &'a PixelBuffer,
}

impl ReadLock<'_> {
    /// Devuelve el plano `index` (`0` en buffers no planares).
    pub fn plane(&self, index: usize) -> Option<Plane<'_>> {
        if index != 0 {
            return None;
        }
        Some(Plane {
            data: self.buf.data.as_slice(),
            stride: self.buf.stride,
            width: self.buf.width,
            height: self.buf.height,
        })
    }
}

/// Buffer único recién creado, listo para escritura desde la CPU.
#[derive(Debug)]
pub struct PixelBufferMut {
    data: Vec<u8>,
    width: usize,
    height: usize,
    stride: usize,
    pixel_format: u32,
    bt601: bool,
}

impl PixelBufferMut {
    /// Ancho del buffer en píxeles.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Alto del buffer en píxeles.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Bloquea la memoria para escritura.
    pub fn lock(&mut self) -> Option<WriteLock<'_>> {
        Some(WriteLock { buf: self })
    }

    /// Convierte el buffer en un [`PixelBuffer`] compartido para publicarlo.
    pub fn into_shared(self) -> PixelBuffer {
        PixelBuffer {
            data: Arc::new(self.data),
            width: self.width,
            height: self.height,
            stride: self.stride,
            pixel_format: self.pixel_format,
            planar: false,
            bt601: self.bt601,
            p3: false,
        }
    }
}

/// Memoria de un [`PixelBufferMut`] bloqueada para escritura.
pub struct WriteLock<'a> {
    buf: &'a mut PixelBufferMut,
}

impl WriteLock<'_> {
    /// Devuelve el plano mutable `index` (`0` en buffers no planares).
    pub fn plane_mut(&mut self, index: usize) -> Option<PlaneMut<'_>> {
        if index != 0 {
            return None;
        }
        Some(PlaneMut {
            data: self.buf.data.as_mut_slice(),
            stride: self.buf.stride,
            width: self.buf.width,
            height: self.buf.height,
        })
    }
}

/// Matriz de conversión de color YCbCr.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorMatrix {
    Bt601,
    Bt709,
}

/// Pool de buffers de píxeles en memoria (stub seguro de Fase 1).
#[derive(Debug)]
pub struct BufferPool {
    pub width: u32,
    pub height: u32,
    pixel_format: u32,
    matrix: ColorMatrix,
}

impl BufferPool {
    /// Crea un pool para buffers de `width × height` píxeles.
    pub fn new(width: u32, height: u32, pixel_format: u32, matrix: ColorMatrix) -> Option<Self> {
        if !(1..=16384).contains(&width) || !(1..=16384).contains(&height) {
            return None;
        }
        Some(Self { width, height, pixel_format, matrix })
    }

    /// Libera buffers sobrantes del pool (no-op en el stub en memoria).
    pub fn release_unused(&self) {}

    /// Reserva un buffer compartido inicializado a cero.
    pub fn next(&self) -> Option<PixelBuffer> {
        self.next_mut().map(PixelBufferMut::into_shared)
    }

    /// Reserva un buffer único inicializado a cero para escribir desde la CPU.
    pub fn next_mut(&self) -> Option<PixelBufferMut> {
        let width = self.width as usize;
        let height = self.height as usize;
        let stride = width.checked_mul(4)?;
        let len = stride.checked_mul(height)?;
        Some(PixelBufferMut {
            data: vec![0u8; len],
            width,
            height,
            stride,
            pixel_format: self.pixel_format,
            bt601: self.matrix == ColorMatrix::Bt601,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_buffer_read_write_roundtrip() {
        let pool = BufferPool::new(4, 2, PIXEL_FORMAT_BGRA, ColorMatrix::Bt709).expect("valid pool");
        let mut buf_mut = pool.next_mut().expect("alloc buffer");
        assert_eq!(buf_mut.width(), 4);
        assert_eq!(buf_mut.height(), 2);

        {
            let mut lock = buf_mut.lock().expect("write lock");
            let plane = lock.plane_mut(0).expect("plane 0");
            assert_eq!(plane.stride, 16);
            plane.data[0..4].copy_from_slice(&[10, 20, 30, 255]);
            assert!(lock.plane_mut(1).is_none());
        }

        let buf = buf_mut.into_shared();
        assert_eq!(buf.width(), 4);
        assert_eq!(buf.height(), 2);
        assert!(!buf.is_planar());
        assert!(buf.is_bgra());
        assert!(!buf.is_bt601());
        assert!(!buf.is_p3());

        let lock = buf.lock_read().expect("read lock");
        let plane = lock.plane(0).expect("plane 0");
        assert_eq!(plane.row(0, 4), &[10, 20, 30, 255]);
        assert!(lock.plane(1).is_none());
    }

    #[test]
    fn buffer_pool_rejects_invalid_dimensions() {
        assert!(BufferPool::new(0, 10, PIXEL_FORMAT_BGRA, ColorMatrix::Bt601).is_none());
        assert!(BufferPool::new(10, 0, PIXEL_FORMAT_BGRA, ColorMatrix::Bt601).is_none());
        assert!(BufferPool::new(16385, 10, PIXEL_FORMAT_BGRA, ColorMatrix::Bt601).is_none());
    }

    #[test]
    fn from_bgra_validates_and_truncates_len() {
        assert!(PixelBuffer::from_bgra(2, 2, vec![0; 15]).is_none());
        let buf = PixelBuffer::from_bgra(2, 2, vec![7; 32]).expect("valid bgra");
        assert!(buf.is_bgra());
        let lock = buf.lock_read().unwrap();
        assert_eq!(lock.plane(0).unwrap().data.len(), 16);
    }

    #[test]
    fn pixel_buffer_equality_is_by_identity() {
        let pool = BufferPool::new(2, 2, PIXEL_FORMAT_BGRA, ColorMatrix::Bt709).expect("valid pool");
        let a = pool.next().expect("buffer a");
        let b = pool.next().expect("buffer b");
        assert_ne!(a, b);
        assert_eq!(a, a.clone());
    }
}

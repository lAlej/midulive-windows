//! Consulta de pantallas activas en Windows (stubs seguros de Fase 1).

/// Pantallas activas del sistema.
///
/// Stub de Fase 1: devuelve una lista vacía hasta integrar enumeración de
/// monitores de Windows.
pub fn active_displays() -> Vec<u32> {
    Vec::new()
}

/// UUID estable de una pantalla (vacío si no está disponible).
///
/// Stub de Fase 1: devuelve una cadena vacía.
pub fn display_uuid(_id: u32) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_stubs_return_empty() {
        assert!(active_displays().is_empty());
        assert!(display_uuid(0).is_empty());
    }
}

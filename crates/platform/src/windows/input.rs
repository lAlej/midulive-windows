//! Captura de botones extra del ratón en Windows (stub seguro de Fase 1).

/// Primer botón que se puede asignar (la rueda). Los anteriores son los principales.
pub const FIRST_EXTRA_BUTTON: i64 = 2;

/// Captura global de los botones extra del ratón.
///
/// Stub no-op en Fase 1: conserva la interfaz pública sin instalar ningún hook
/// del sistema.
#[derive(Debug, Default)]
pub struct MouseButtonHook;

impl MouseButtonHook {
    /// Inicia el hook de botones extra del ratón.
    ///
    /// Stub no-op en Fase 1: no lanza hilos ni registra callbacks en el sistema.
    pub fn start(_on_press: impl Fn(i64) + Send + 'static) -> Self {
        Self
    }

    /// Configura el conjunto de botones extra a capturar (no-op en Fase 1).
    pub fn set_buttons(&self, _buttons: impl IntoIterator<Item = i64>) {}

    /// Activa o desactiva el modo de aprendizaje de botones (no-op en Fase 1).
    pub fn set_learning(&self, _on: bool) {}
}

/// Indica si la aplicación dispone de permisos para escuchar botones del ratón.
///
/// En Windows no existe el permiso de Accesibilidad de macOS, por lo que
/// devuelve `true`.
pub fn has_permission() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_hook_stub_is_noop() {
        let hook = MouseButtonHook::start(|_| {});
        hook.set_buttons([FIRST_EXTRA_BUTTON, 3, 4]);
        hook.set_learning(true);
        hook.set_learning(false);
        assert!(has_permission());
    }
}

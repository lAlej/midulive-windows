//! Información y ajustes del proceso en Windows (stubs seguros de Fase 1).

/// Clase de calidad de servicio (QoS) de un hilo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadQos {
    /// Plazos de cada frame o bloque de audio.
    UserInteractive,
    /// Trabajo que alguien espera (decodificar vídeo, enviar a la red).
    UserInitiated,
    /// Trabajo de fondo sin plazo estricto.
    Utility,
}

/// Fija la QoS del hilo actual.
///
/// Stub no-op en Fase 1: devuelve `false` indicando que no se modificó la
/// prioridad nativa del hilo.
pub fn set_thread_qos(_qos: ThreadQos) -> bool {
    false
}

/// Ejecuta `work` en un hilo desacoplado llamado `name`, capturando pánicos
/// para evitar abortar el proceso en tareas en segundo plano.
pub fn spawn_detached(name: &str, work: impl FnOnce() + Send + 'static) {
    let clean: String = name.chars().filter(|&c| c != '\0').collect();
    let spawned = std::thread::Builder::new().name(clean).spawn(move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
    });
    if let Err(e) = spawned {
        log::error!("No se pudo crear el hilo {name}: {e}");
    }
}

/// Segundos de CPU consumidos por el proceso.
///
/// Stub de Fase 1: devuelve `0.0`.
pub fn cpu_time_secs() -> f64 {
    0.0
}

/// Memoria física del proceso, en bytes.
///
/// Stub de Fase 1: devuelve `None`.
pub fn phys_footprint() -> Option<u64> {
    None
}

/// Consulta `sysctl` de texto (exclusiva de BSD/macOS).
///
/// En Windows siempre devuelve `None`.
pub fn sysctl_string(_name: &str) -> Option<String> {
    None
}

/// Consulta `sysctl` numérica (exclusiva de BSD/macOS).
///
/// En Windows siempre devuelve `None`.
pub fn sysctl_u64(_name: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn qos_and_sysctl_stubs() {
        assert!(!set_thread_qos(ThreadQos::UserInteractive));
        assert!(!set_thread_qos(ThreadQos::UserInitiated));
        assert!(!set_thread_qos(ThreadQos::Utility));
        assert_eq!(sysctl_string("machdep.cpu.brand_string"), None);
        assert_eq!(sysctl_u64("hw.memsize"), None);
        assert_eq!(cpu_time_secs(), 0.0);
        assert_eq!(phys_footprint(), None);
    }

    #[test]
    fn spawn_detached_runs_work() {
        let (tx, rx) = mpsc::channel();
        spawn_detached("test-detached", move || {
            let _ = tx.send(42);
        });
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)), Ok(42));
    }
}

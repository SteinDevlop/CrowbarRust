//! cr-gui::job — trabajos en segundo plano con informe de progreso.
//!
//! Un `Job` ejecuta una clausura en un hilo separado, reportando eventos de
//! progreso a través de `ProgressSink` y permitiendo cancelación mediante
//! `CancelToken`. El estado se consulta con `poll` sin bloquear.

use std::panic::AssertUnwindSafe;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread;

use cr_app::ports::{CancelToken, ProgressEvent, ProgressSink};

/// Estado de un trabajo en segundo plano.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum JobState {
    /// El trabajo está en ejecución.
    Running,
    /// El trabajo terminó con éxito.
    Done,
    /// El trabajo falló con el mensaje dado.
    Failed(String),
    /// El trabajo fue cancelado.
    Cancelled,
}

/// Trabajo en segundo plano.
///
/// Se crea con `Job::spawn` y su estado se consulta con `poll`.
/// Al hacer `drop` se espera a que el hilo termine.
#[allow(dead_code)]
pub struct Job {
    state: Arc<Mutex<JobState>>,
    cancelled: Arc<AtomicBool>,
    events: Arc<Mutex<Vec<ProgressEvent>>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Job {
    /// Ejecuta `f` en un hilo separado.
    ///
    /// `f` recibe un `ProgressSink` para reportar eventos y un `CancelToken`
    /// para consultar si se solicitó cancelación. Devuelve `Job` para consultar
    /// el estado con `poll` y los eventos con `events`.
    #[allow(dead_code)]
    pub fn spawn<F>(f: F) -> Self
    where
        F: FnOnce(&dyn ProgressSink, &CancelToken) -> Result<(), String> + Send + 'static,
    {
        let state: Arc<Mutex<JobState>> = Arc::new(Mutex::new(JobState::Running));
        let cancelled: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let events: Arc<Mutex<Vec<ProgressEvent>>> = Arc::new(Mutex::new(Vec::new()));

        let state_clone = state.clone();
        let cancelled_clone = cancelled.clone();
        let events_clone = events.clone();

        let handle = thread::spawn(move || {
            let sink = EventSink {
                events: events_clone,
            };
            let cancel = CancelToken::shared(cancelled_clone.clone());

            let result = std::panic::catch_unwind(AssertUnwindSafe(|| f(&sink, &cancel)));

            let final_state = match result {
                Ok(Ok(())) => JobState::Done,
                Ok(Err(msg)) => {
                    if cancelled_clone.load(Ordering::SeqCst) {
                        JobState::Cancelled
                    } else {
                        JobState::Failed(msg)
                    }
                }
                Err(_) => JobState::Failed("el trabajo provocó un panic".to_string()),
            };

            *state_clone.lock().expect("job state mutex poisoned") = final_state;
        });

        Self {
            state,
            cancelled,
            events,
            handle: Some(handle),
        }
    }

    /// Devuelve el estado actual del trabajo sin bloquear.
    ///
    /// Una vez que el trabajo alcanza un estado terminal (`Done`, `Failed` o
    /// `Cancelled`), `poll` sigue devolviendo ese estado.
    #[allow(dead_code)]
    pub fn poll(&mut self) -> JobState {
        self.state.lock().expect("job state mutex poisoned").clone()
    }

    /// Devuelve los eventos de progreso reportados por el trabajo.
    #[allow(dead_code)]
    pub fn events(&self) -> Vec<ProgressEvent> {
        self.events.lock().expect("events mutex poisoned").clone()
    }

    /// Solicita cancelación del trabajo.
    ///
    /// El trabajo puede consultar la cancelación mediante el `CancelToken`
    /// que recibe en su clausura.
    #[allow(dead_code)]
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// `ProgressSink` que almacena eventos en un buffer compartido.
#[allow(dead_code)]
struct EventSink {
    events: Arc<Mutex<Vec<ProgressEvent>>>,
}

impl ProgressSink for EventSink {
    fn report(&self, event: ProgressEvent) {
        let mut events = self.events.lock().expect("events mutex poisoned");
        if events.len() < 10_000 {
            events.push(event);
        }
    }
}

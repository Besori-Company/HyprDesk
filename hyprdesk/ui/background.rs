// Blocking work kept off the UI thread / Trabajo bloqueante fuera del hilo de la UI

use iced::Task;

pub fn blocking<T, M>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
    done: impl Fn(Result<T, String>) -> M + Send + 'static,
) -> Task<M>
where
    T: Send + 'static,
    M: Send + 'static,
{
    Task::perform(
        async move {
            tokio::task::spawn_blocking(work)
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
        },
        done,
    )
}

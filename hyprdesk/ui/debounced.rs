// Slider values applied after a short pause, then kept or reverted by the user.
// Valores de deslizador que se aplican tras una breve pausa y el usuario mantiene o revierte.

use iced::Task;
use std::time::Duration;

// Sends a message after a delay / Envía un mensaje tras una espera
pub fn after<Message: Clone + Send + 'static>(delay: Duration, message: Message) -> Task<Message> {
    Task::perform(async move { tokio::time::sleep(delay).await }, move |_| message.clone())
}

// One slider value and its keep/revert state / Un valor de deslizador y su estado de mantener/revertir
#[derive(Debug, Clone)]
pub struct Debounced {
    // What the slider shows / Lo que muestra el deslizador
    pub value: u32,
    // What the system has now / Lo que tiene el sistema ahora
    pub applied: u32,
    // Value before the unconfirmed changes / Valor antes de los cambios sin confirmar
    revert_to: Option<u32>,
    // Only the newest slider move gets applied / Solo se aplica el movimiento más reciente
    stamp: u64,
}

impl Debounced {
    pub fn new(value: u32) -> Self {
        Self {
            value,
            applied: value,
            revert_to: None,
            stamp: 0,
        }
    }

    // Returns the stamp to apply later / Devuelve el sello para aplicarlo después
    pub fn change(&mut self, value: u32) -> u64 {
        self.value = value;
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }

    pub fn is_latest(&self, stamp: u64) -> bool {
        stamp == self.stamp
    }

    // The first change remembers where to go back to / El primer cambio recuerda a dónde volver
    pub fn mark_applied(&mut self, value: u32) {
        if self.revert_to.is_none() {
            self.revert_to = Some(self.applied);
        }
        self.applied = value;
    }

    pub fn is_pending(&self) -> bool {
        self.revert_to.is_some()
    }

    pub fn keep(&mut self) {
        self.revert_to = None;
    }

    // Returns the old value and shows it again / Devuelve el valor anterior y lo vuelve a mostrar
    pub fn take_revert(&mut self) -> Option<u32> {
        let previous = self.revert_to.take()?;
        self.value = previous;
        self.applied = previous;
        Some(previous)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_change_is_applied() {
        let mut setting = Debounced::new(50);
        let first = setting.change(60);
        let second = setting.change(70);
        assert!(!setting.is_latest(first));
        assert!(setting.is_latest(second));
    }

    #[test]
    fn revert_goes_back_to_before_the_first_unconfirmed_change() {
        let mut setting = Debounced::new(50);
        setting.mark_applied(60);
        setting.mark_applied(70);
        assert!(setting.is_pending());
        assert_eq!(setting.take_revert(), Some(50));
        assert_eq!((setting.value, setting.applied), (50, 50));
        assert!(!setting.is_pending());
    }

    #[test]
    fn keep_forgets_the_old_value() {
        let mut setting = Debounced::new(50);
        setting.mark_applied(60);
        setting.keep();
        assert_eq!(setting.take_revert(), None);
        assert_eq!(setting.applied, 60);
    }
}

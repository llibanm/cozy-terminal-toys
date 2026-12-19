use crate::pet::Pet;
use crate::pet_error::ErrorLog;

// Architecture TEA (The Elm Architecture / MVU : Model - View - Update)
//
// Pourquoi ce choix en Rust avec `ratatui` ?
// - Flux de données unidirectionnel : évite les conflits avec le borrow checker.
//   1. Model  (`App`, `Pet`, `ErrorLog`) : détient tout l'état de l'application.
//   2. Action (`enum Action`)            : décrit chaque événement (touche clavier, tick, quitter).
//   3. Update (`App::update`)            : seul endroit qui modifie le Model à partir d'une Action.
//   4. View   (`ui::render`)             : fonction pure en lecture seule (`&App`) qui dessine l'UI.
// - Découplage & testabilité : on peut tester toute la logique en envoyant des `Action`
//   dans `cargo test`, sans avoir besoin d'ouvrir un terminal.
// - Recommandé par `ratatui` et facilement réutilisable pour les autres projets (`boids`, `lan-drop`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Feed,
    Play,
    ToggleSleep,
    Tick,
    Quit,
}

pub struct App {
    pub pet: Pet,
    pub errors: ErrorLog,
    pub should_quit: bool,
}

impl App {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            pet: Pet::new(name),
            errors: ErrorLog::new(),
            should_quit: false,
        }
    }

    pub fn update(&mut self, action: Action) {
        match action {
            Action::Feed => self.pet.feed(&mut self.errors),
            Action::Play => self.pet.play(&mut self.errors),
            Action::ToggleSleep => self.pet.toggle_sleep(),
            Action::Tick => self.pet.step(),
            Action::Quit => self.should_quit = true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet_error::PetError;

    #[test]
    fn app_new_initializes_state() {
        let app = App::new("Tama");
        assert_eq!(app.pet.name, "Tama");
        assert_eq!(app.pet.hunger, 80);
        assert_eq!(app.pet.happiness, 80);
        assert_eq!(app.pet.energy, 80);
        assert!(!app.pet.sleeping);
        assert_eq!(app.pet.tick, 0);
        assert!(app.errors.get_vec().is_empty());
        assert!(!app.should_quit);
    }

    #[test]
    fn app_update_handles_all_actions() {
        let mut app = App::new("Tama");
        app.pet.hunger = 50;
        app.pet.happiness = 50;
        app.pet.energy = 80;

        // Feed
        app.update(Action::Feed);
        assert_eq!(app.pet.hunger, 80);
        assert!(app.errors.get_vec().is_empty());

        // Play
        app.update(Action::Play);
        assert_eq!(app.pet.happiness, 77);
        assert_eq!(app.pet.energy, 65);
        assert!(app.errors.get_vec().is_empty());

        // ToggleSleep + error logging when sleeping
        app.update(Action::ToggleSleep);
        assert!(app.pet.sleeping);
        app.update(Action::Feed);
        assert_eq!(app.errors.last(), Some(PetError::Sleeping));
        app.update(Action::Play);
        assert_eq!(
            app.errors.get_vec(),
            &[PetError::Sleeping, PetError::Sleeping]
        );
        app.update(Action::ToggleSleep);
        assert!(!app.pet.sleeping);

        // Tick
        app.update(Action::Tick);
        assert_eq!(app.pet.tick, 1);

        // Quit (and idempotency)
        assert!(!app.should_quit);
        app.update(Action::Quit);
        assert!(app.should_quit);
        app.update(Action::Quit);
        assert!(app.should_quit);
    }
}

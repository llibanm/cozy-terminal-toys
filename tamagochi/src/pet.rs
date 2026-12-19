use crate::pet_error::{ErrorLog, PetError};
use rand::Rng;
use serde::{Deserialize, Serialize};
//#[Derive()] demande au compilateur de générer automatiquement plusieurs trait
//qui sont équivalent à des interfaces pour l'enum Mood sans avoir à les coder à la main

// Debug permet d'afficher la valeur pour le debug {:?}
//clone permet de dupliquer la valeur avec .clone()
//copy indique que le type est légé et donc peut être copié automatiquement au lieu d'être déplacé
// PartialEq permet de comparer pluseirs valeurs avec == et !=
//Eq compléte PartialEQ

const MAX_STAT: u8 = 100;
const INITIAL_HUNGER: u8 = 80;
const INITIAL_HAPPINESS: u8 = 80;
const INITIAL_ENERGY: u8 = 80;

const MAX_TICKS_WITHOUT_UPDATE: u64 = 8;
const UPDATE_PROBABILITY: f64 = 0.25;
const STAT_DECAY: u8 = 1;
const SLEEP_ENERGY_REGEN: u8 = 1;

const FOOD_VALUE: u8 = 30;
const PLAY_VALUE: u8 = 27;
const ENERGY_CONSUMPTION: u8 = 15;

const THRESHOLD_HUNGER: u8 = 30;
const THRESHOLD_ENERGY: u8 = 25;
const THRESHOLD_HAPPINESS: u8 = 35;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Happy,
    Hungry,
    Tired,
    Sleeping,
    Sad,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pet {
    pub name: String,
    pub hunger: u8,
    pub happiness: u8,
    pub energy: u8,
    pub sleeping: bool,
    pub tick: u64,
    pub tick_since_update: u64,
    //tick is used for simulation loops
}

impl Pet {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            hunger: INITIAL_HUNGER,
            happiness: INITIAL_HAPPINESS,
            energy: INITIAL_ENERGY,
            sleeping: false,
            tick: 0,
            tick_since_update: 0,
        }
    }

    pub fn mood(&self) -> Mood {
        match (
            self.is_sleeping(),
            self.is_hungry(),
            self.is_tired(),
            self.is_happy(),
        ) {
            (true, _, _, _) => Mood::Sleeping,
            (_, true, _, _) => Mood::Hungry,
            (_, _, true, _) => Mood::Tired,
            (_, _, _, false) => Mood::Sad,
            _ => Mood::Happy,
        }
    }

    pub fn update(&mut self) {
        match self.is_sleeping() {
            true => {
                self.energy = self.energy.saturating_add(SLEEP_ENERGY_REGEN).min(MAX_STAT);
                self.hunger = self.hunger.saturating_sub(STAT_DECAY);
            }
            false => {
                self.energy = self.energy.saturating_sub(STAT_DECAY);
                self.hunger = self.hunger.saturating_sub(STAT_DECAY);
                self.happiness = self.happiness.saturating_sub(STAT_DECAY);
            }
        }
    }

    pub fn step(&mut self) {
        self.tick = self.tick.saturating_add(1);
        self.tick_since_update = self.tick_since_update.saturating_add(1);

        let val: bool = rand::rng().random_bool(UPDATE_PROBABILITY);
        //le _ devant val sert à dire au compilateur "je sais que je n'ai pas encore utilisé cette vaiable
        // ne génére pas de warnings."

        match (val, self.has_reached_max_ticks()) {
            (true, _) | (_, true) => {
                self.update();
                self.tick_since_update = 0;
            }
            _ => {}
        }
    }

    pub fn feed(&mut self, errors: &mut ErrorLog) {
        match (self.is_sleeping(), self.hunger) {
            (true, _) => errors.push(PetError::Sleeping),
            (_, MAX_STAT..) => errors.push(PetError::TooFull),
            _ => {
                self.hunger = self.hunger.saturating_add(FOOD_VALUE).min(MAX_STAT);
            }
        }
    }

    pub fn play(&mut self, errors: &mut ErrorLog) {
        match (self.is_sleeping(), self.is_tired(), self.happiness) {
            (true, _, _) => errors.push(PetError::Sleeping),
            (_, true, _) => errors.push(PetError::TooTired),
            // 0.. veut dire supérieur à 0
            (_, _, MAX_STAT..) => errors.push(PetError::TooJoyous),
            _ => {
                self.happiness = self.happiness.saturating_add(PLAY_VALUE).min(MAX_STAT);
                self.energy = self.energy.saturating_sub(ENERGY_CONSUMPTION);
            }
        }
    }

    pub fn toggle_sleep(&mut self) {
        self.sleeping = !self.sleeping;
    }

    /// Returns `true` if the pet's happiness is above the happiness threshold.
    pub fn is_happy(&self) -> bool {
        self.happiness > THRESHOLD_HAPPINESS
    }

    /// Returns `true` if the pet's energy is at or below the tired threshold.
    pub fn is_tired(&self) -> bool {
        self.energy <= THRESHOLD_ENERGY
    }

    /// Returns `true` if the pet is currently sleeping.
    pub fn is_sleeping(&self) -> bool {
        self.sleeping
    }

    /// Returns `true` if the pet's hunger is at or below the hunger threshold.
    pub fn is_hungry(&self) -> bool {
        self.hunger <= THRESHOLD_HUNGER
    }

    /// Returns `true` if `tick_since_update` has reached `MAX_TICKS_WITHOUT_UPDATE`.
    pub fn has_reached_max_ticks(&self) -> bool {
        self.tick_since_update >= MAX_TICKS_WITHOUT_UPDATE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_new_initial_values() {
        let pet = Pet::new("Mochi");
        assert_eq!(pet.name, "Mochi");
        assert_eq!(pet.hunger, INITIAL_HUNGER);
        assert_eq!(pet.happiness, INITIAL_HAPPINESS);
        assert_eq!(pet.energy, INITIAL_ENERGY);
        assert!(!pet.sleeping);
        assert_eq!(pet.tick, 0);
        assert_eq!(pet.tick_since_update, 0);
        assert_eq!(pet.mood(), Mood::Happy);
    }

    #[test]
    fn update_awake_decays_and_clamps_at_zero() {
        let mut pet = Pet::new("Mochi");
        pet.update();
        assert_eq!(pet.hunger, INITIAL_HUNGER - STAT_DECAY);
        assert_eq!(pet.happiness, INITIAL_HAPPINESS - STAT_DECAY);
        assert_eq!(pet.energy, INITIAL_ENERGY - STAT_DECAY);

        pet.hunger = 0;
        pet.happiness = 0;
        pet.energy = 0;
        pet.update();
        assert_eq!(pet.hunger, 0);
        assert_eq!(pet.happiness, 0);
        assert_eq!(pet.energy, 0);
    }

    #[test]
    fn update_sleeping_regens_energy_and_clamps_bounds() {
        let mut pet = Pet::new("Mochi");
        pet.sleeping = true;
        pet.energy = 50;
        pet.hunger = 50;
        pet.happiness = 50;
        pet.update();
        assert_eq!(pet.energy, 50 + SLEEP_ENERGY_REGEN);
        assert_eq!(pet.hunger, 50 - STAT_DECAY);
        assert_eq!(pet.happiness, 50);

        pet.energy = MAX_STAT;
        pet.hunger = 0;
        pet.update();
        assert_eq!(pet.energy, MAX_STAT);
        assert_eq!(pet.hunger, 0);
        assert_eq!(pet.happiness, 50);
    }

    #[test]
    fn feed_clamps_at_max_and_reports_errors() {
        let mut errors = ErrorLog::new();
        let mut pet = Pet::new("Mochi");

        pet.hunger = 40;
        pet.feed(&mut errors);
        assert_eq!(pet.hunger, 40 + FOOD_VALUE);
        assert!(errors.get_vec().is_empty());

        // 80 + 30 clamps to 100.
        pet.hunger = INITIAL_HUNGER;
        pet.feed(&mut errors);
        assert_eq!(pet.hunger, MAX_STAT);
        assert!(errors.get_vec().is_empty());

        // Feeding at 100 pushes TooFull and leaves hunger unchanged.
        pet.feed(&mut errors);
        assert_eq!(pet.hunger, MAX_STAT);
        assert_eq!(errors.last(), Some(PetError::TooFull));

        // Sleeping overrides TooFull and does not mutate hunger.
        pet.sleeping = true;
        pet.hunger = 50;
        pet.feed(&mut errors);
        assert_eq!(pet.hunger, 50);
        assert_eq!(errors.last(), Some(PetError::Sleeping));
    }

    #[test]
    fn play_clamps_happiness_consumes_energy_and_reports_errors() {
        let mut errors = ErrorLog::new();
        let mut pet = Pet::new("Mochi");

        pet.happiness = 50;
        pet.energy = 80;
        pet.play(&mut errors);
        assert_eq!(pet.happiness, 50 + PLAY_VALUE);
        assert_eq!(pet.energy, 80 - ENERGY_CONSUMPTION);
        assert!(errors.get_vec().is_empty());

        // 80 + 27 clamps to 100.
        pet.happiness = INITIAL_HAPPINESS;
        pet.energy = 26;
        pet.play(&mut errors);
        assert_eq!(pet.happiness, MAX_STAT);
        assert_eq!(pet.energy, 26 - ENERGY_CONSUMPTION);
        assert!(errors.get_vec().is_empty());

        // At max happiness and not tired -> TooJoyous, energy unchanged.
        pet.energy = 50;
        pet.play(&mut errors);
        assert_eq!(pet.happiness, MAX_STAT);
        assert_eq!(pet.energy, 50);
        assert_eq!(errors.last(), Some(PetError::TooJoyous));

        // Tired (even at max happiness) -> TooTired, stats unchanged.
        pet.energy = THRESHOLD_ENERGY;
        pet.play(&mut errors);
        assert_eq!(pet.happiness, MAX_STAT);
        assert_eq!(pet.energy, THRESHOLD_ENERGY);
        assert_eq!(errors.last(), Some(PetError::TooTired));

        // Sleeping (even when tired and at max happiness) -> Sleeping, stats unchanged.
        pet.sleeping = true;
        pet.play(&mut errors);
        assert_eq!(pet.happiness, MAX_STAT);
        assert_eq!(pet.energy, THRESHOLD_ENERGY);
        assert_eq!(errors.last(), Some(PetError::Sleeping));
    }

    #[test]
    fn toggle_sleep_flips_state() {
        let mut pet = Pet::new("Mochi");
        assert!(!pet.is_sleeping());
        pet.toggle_sleep();
        assert!(pet.is_sleeping());
        pet.toggle_sleep();
        assert!(!pet.is_sleeping());
    }

    #[test]
    fn boolean_helpers_exact_boundaries() {
        let mut pet = Pet::new("Mochi");

        for (happiness, expected) in [
            (0, false),
            (THRESHOLD_HAPPINESS, false),
            (THRESHOLD_HAPPINESS + 1, true),
            (MAX_STAT, true),
        ] {
            pet.happiness = happiness;
            assert_eq!(pet.is_happy(), expected, "happiness={happiness}");
        }

        for (energy, expected) in [
            (0, true),
            (THRESHOLD_ENERGY, true),
            (THRESHOLD_ENERGY + 1, false),
            (MAX_STAT, false),
        ] {
            pet.energy = energy;
            assert_eq!(pet.is_tired(), expected, "energy={energy}");
        }

        for (hunger, expected) in [
            (0, true),
            (THRESHOLD_HUNGER, true),
            (THRESHOLD_HUNGER + 1, false),
            (MAX_STAT, false),
        ] {
            pet.hunger = hunger;
            assert_eq!(pet.is_hungry(), expected, "hunger={hunger}");
        }

        for sleeping in [false, true] {
            pet.sleeping = sleeping;
            assert_eq!(pet.is_sleeping(), sleeping);
        }

        for (ticks, expected) in [
            (0, false),
            (MAX_TICKS_WITHOUT_UPDATE - 1, false),
            (MAX_TICKS_WITHOUT_UPDATE, true),
            (MAX_TICKS_WITHOUT_UPDATE + 1, true),
        ] {
            pet.tick_since_update = ticks;
            assert_eq!(
                pet.has_reached_max_ticks(),
                expected,
                "tick_since_update={ticks}"
            );
        }
    }

    #[test]
    fn mood_transitions_and_strict_precedence() {
        let cases = [
            // (sleeping, hunger, energy, happiness, expected_mood)
            (false, 80, 80, 80, Mood::Happy),
            (
                false,
                THRESHOLD_HUNGER + 1,
                THRESHOLD_ENERGY + 1,
                THRESHOLD_HAPPINESS + 1,
                Mood::Happy,
            ),
            (
                false,
                THRESHOLD_HUNGER + 1,
                THRESHOLD_ENERGY + 1,
                THRESHOLD_HAPPINESS,
                Mood::Sad,
            ),
            // Tired overrides Sad
            (
                false,
                THRESHOLD_HUNGER + 1,
                THRESHOLD_ENERGY,
                THRESHOLD_HAPPINESS,
                Mood::Tired,
            ),
            // Hungry overrides Tired and Sad
            (
                false,
                THRESHOLD_HUNGER,
                THRESHOLD_ENERGY,
                THRESHOLD_HAPPINESS,
                Mood::Hungry,
            ),
            // Sleeping overrides Hungry, Tired, and Sad
            (true, 0, 0, 0, Mood::Sleeping),
        ];

        for (sleeping, hunger, energy, happiness, expected) in cases {
            let mut pet = Pet::new("Mochi");
            pet.sleeping = sleeping;
            pet.hunger = hunger;
            pet.energy = energy;
            pet.happiness = happiness;
            assert_eq!(
                pet.mood(),
                expected,
                "sleeping={sleeping}, hunger={hunger}, energy={energy}, happiness={happiness}"
            );
        }
    }

    #[test]
    fn step_increments_tick_and_forces_update_at_max_ticks() {
        let mut pet = Pet::new("Mochi");
        pet.tick_since_update = MAX_TICKS_WITHOUT_UPDATE - 1;
        pet.step();

        assert_eq!(pet.tick, 1);
        assert_eq!(pet.tick_since_update, 0);
        assert_eq!(pet.hunger, INITIAL_HUNGER - STAT_DECAY);
        assert_eq!(pet.happiness, INITIAL_HAPPINESS - STAT_DECAY);
        assert_eq!(pet.energy, INITIAL_ENERGY - STAT_DECAY);

        let mut fresh = Pet::new("Mochi");
        for i in 1..=MAX_TICKS_WITHOUT_UPDATE {
            fresh.step();
            assert_eq!(fresh.tick, i);
        }
        assert!(fresh.hunger < INITIAL_HUNGER);
        assert!(fresh.happiness < INITIAL_HAPPINESS);
        assert!(fresh.energy < INITIAL_ENERGY);
        assert!(fresh.tick_since_update < MAX_TICKS_WITHOUT_UPDATE);
    }
}

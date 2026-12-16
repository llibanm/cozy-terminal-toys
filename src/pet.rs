use rand::Rng;

//#[Derive()] demande au compilateur de générer automatiquement plusieurs trait
//qui sont équivalent à des interfaces pour l'enum Mood sans avoir à les coder à la main

// Debug permet d'afficher la valeur pour le debug {:?}
//clone permet de dupliquer la valeur avec .clone()
//copy indique que le type est légé et donc peut être copié automatiquement au lieu d'être déplacé
// PartialEq permet de comparer pluseirs valeurs avec == et !=
//Eq compléte PartialEQ

const MAX_TICKS_WITHOUT_UPDATE: u64 = 8;
const FOOD_VALUE: u8 = 30;
const PLAY_VALUE: u8 = 27;
const ENERGY_COMSUMPTION: u8 = 15;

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

#[derive(Debug, Clone)]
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
            hunger: 80,
            happiness: 80,
            energy: 80,
            sleeping: false,
            tick: 0,
            tick_since_update: 0,
        }
    }

    pub fn mood(&self) -> Mood {
        match (self.sleeping, self.hunger, self.energy, self.happiness) {
            (true, _, _, _) => Mood::Sleeping,
            (_, ..=THRESHOLD_HUNGER, _, _) => Mood::Hungry,
            (_, _, ..=THRESHOLD_ENERGY, _) => Mood::Tired,
            (_, _, _, ..=THRESHOLD_HAPPINESS) => Mood::Sad,
            _ => Mood::Happy,
        }
    }

    pub fn update(&mut self) {
        if self.sleeping {
            self.energy = self.energy.saturating_add(1).min(100);
            self.hunger = self.hunger.saturating_sub(1);
        } else {
            self.energy = self.energy.saturating_sub(1);
            self.hunger = self.hunger.saturating_sub(1);
            self.happiness = self.happiness.saturating_sub(1);
        }
    }

    pub fn step(&mut self) {
        self.tick = self.tick.saturating_add(1);
        self.tick_since_update = self.tick_since_update.saturating_add(1);

        let val: bool = rand::rng().random_bool(0.25);
        //le _ devant val sert à dire au compilateur "je sais que je n'ai pas encore utilisé cette vaiable
        // ne génére pas de warnings."

        if self.tick_since_update >= MAX_TICKS_WITHOUT_UPDATE || val {
            self.update();
            self.tick_since_update = 0;
        }
    }

    pub fn feed(&mut self) {
        if !self.sleeping {
            self.hunger = self.hunger.saturating_add(FOOD_VALUE).min(100);
        }
    }

    pub fn play(&mut self) {
        if !self.sleeping {
            if self.energy >= THRESHOLD_ENERGY {
                self.happiness = self.happiness.saturating_add(PLAY_VALUE).min(100);
                self.energy = self.energy.saturating_sub(ENERGY_COMSUMPTION).max(0);
            }
            //exeption error message about energy here
        }
        //exeption error message about sleeping here
    }
}

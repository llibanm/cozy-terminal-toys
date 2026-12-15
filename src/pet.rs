
//#[Derive()] demande au compilateur de générer automatiquement plusieurs trait
//qui sont équivalent à des interfaces pour l'enum Mood sans avoir à les coder à la main

// Debug permet d'afficher la valeur pour le debug {:?}
//clone permet de dupliquer la valeur avec .clone()
//copy indique que le type est légé et donc peut être copié automatiquement au lieu d'être déplacé
// PartialEq permet de comparer pluseirs valeurs avec == et !=
//Eq compléte PartialEQ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood{
    Happy,Hungry,Tired,Sleeping,Sad
}


#[derive(Debug, Clone)]
pub struct Pet{
    pub name:String,
    pub hunger: u8,
    pub happiness : u8,
    pub energy: u8,
    pub sleeping: bool,
    pub tick: u64,
    //tick is used for simulation loops
}

impl Pet{
    pub fn new(name:impl Into<String>)-> Self{
        Self{
            name: name.into(),
            hunger:80,
            happiness:80,
            energy:80,
            sleeping:false,
            tick: 0
        }
    }

    pub fn mood(&self) -> Mood {
    
        match(self.sleeping,
            self.hunger,
            self.energy,
            self.happiness){
            (true,_,_,_) => Mood::Sleeping,
            (_,..=30,_,_) => Mood::Hungry,
            (_,_,..=25,_) => Mood::Tired,
            (_,_,_,..=35) => Mood::Sad,
            _=> Mood::Happy,
        }
        
    }

}

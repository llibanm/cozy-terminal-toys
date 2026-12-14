#[derive(Debug, Clone, Copy, PartialEq, Eq)]

//#[Derive()] demande au compilateur de générer automatiquement plusieurs trait
//qui sont équivalent à des interfaces pour l'enum Mood sans avoir à les coder à la main

// Debug permet d'afficher la valeur pour le debug {:?}
//clone permet de dupliquer la valeur avec .clone()
//copy indique que le type est légé et donc peut être copié automatiquement au lieu d'être déplacé
// PartialEq permet de comparer pluseirs valeurs avec == et !=
//Eq compléte PartialEQ

pub enum Mood{
    Happy,Hungry,Tired,Sleeping,Sad
}
#[derive(Debug,Clone, Copy, PartialEq, Eq)]
pub enum PetError{
    Sleeping,
    TooTired,
    TooFull,
    TooJoyous,
}

pub struct ErrorLog{
    pub errors: Vec<PetError>
}

impl ErrorLog{
    pub fn new() -> Self{
       Self{
        errors:Vec::new(),
       } 
    }

    pub fn push(&mut self, err:PetError){
        self.errors.push(err);
    }

    pub fn last(self) -> Option<PetError>{
        //option <> est utilisé pour représenter deux possibilité
        // soit il y a une valeur, soit il n'y en a pas

        self.errors.last().copied()
    }

    pub fn pop(&mut self) -> Option<PetError>{
        self.errors.pop()
    }

    pub fn getVec(&self) -> Vec<PetError>{
        self.errors.clone()
    }
}
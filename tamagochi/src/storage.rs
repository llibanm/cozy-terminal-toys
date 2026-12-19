use crate::pet::Pet;
use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedState {
    pub pet: Pet,
    pub last_updated: u64,
}

impl SavedState {

    pub fn state_path() -> PathBuf {
        //retourne un BathBuf, un chemin de fichier possédé en mémoire

        let base = match env::var("XDG_DATA_HOME") {
            //match env::var lit la variable environnement XDG_DATA_HOME 
            //qui retourne un Result<String,VarError> (Result<T,E> est un enum pour représenter une
            //opération qui peut réussir ou échouer)
            //et stocke dans base 

            Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
            //si XDG_DATA_HOME existe (Ok) et n'est pas vide (match guard `if`),
            //convertit la String `dir` en PathBuf
            

            _ => match env::var("HOME") {
            //sinon, on prend Home

                Ok(home) if !home.is_empty() => PathBuf::from(home).join(".local").join("share"),
            
                _ => PathBuf::from("."),
                //sinon, on se rabat sur .
            },
        };

        base.join("tamagochi").join("state.json")
        //ajoute tamagochi/state.json au chemin base
    }

}

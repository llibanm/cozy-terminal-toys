use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetError {
    Sleeping,
    TooTired,
    TooFull,
    TooJoyous,
}

impl fmt::Display for PetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PetError::Sleeping => write!(f, "Pet is sleeping"),
            PetError::TooTired => write!(f, "Pet is too tired to play"),
            PetError::TooFull => write!(f, "Pet is already full"),
            PetError::TooJoyous => write!(f, "Pet is already at max happiness"),
        }
    }
}

impl std::error::Error for PetError {}

pub struct ErrorLog {
    pub errors: Vec<PetError>,
}

impl ErrorLog {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    pub fn push(&mut self, err: PetError) {
        self.errors.push(err);
    }

    pub fn last(&self) -> Option<PetError> {
        //option <> est utilisé pour représenter deux possibilité
        // soit il y a une valeur, soit il n'y en a pas

        self.errors.last().copied()
    }

    #[allow(dead_code)]
    pub fn pop(&mut self) -> Option<PetError> {
        self.errors.pop()
    }

    #[allow(dead_code)]
    pub fn get_vec(&self) -> &[PetError] {
        &self.errors
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.errors.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn pet_error_display_and_error_trait() {
        let cases = [
            (PetError::Sleeping, "Pet is sleeping"),
            (PetError::TooTired, "Pet is too tired to play"),
            (PetError::TooFull, "Pet is already full"),
            (PetError::TooJoyous, "Pet is already at max happiness"),
        ];

        for (err, expected) in cases {
            assert_eq!(err.to_string(), expected);
            let dyn_err: &dyn Error = &err;
            assert_eq!(dyn_err.to_string(), expected);
            assert!(dyn_err.source().is_none());
        }
    }

    #[test]
    fn error_log_new_starts_empty() {
        let mut log = ErrorLog::new();
        assert!(log.get_vec().is_empty());
        assert_eq!(log.last(), None);
        assert_eq!(log.pop(), None);
    }

    #[test]
    fn error_log_push_last_pop_get_vec_and_clear() {
        let mut log = ErrorLog::new();
        log.push(PetError::Sleeping);
        log.push(PetError::TooTired);
        log.push(PetError::TooFull);

        assert_eq!(
            log.get_vec(),
            &[PetError::Sleeping, PetError::TooTired, PetError::TooFull]
        );
        // `last()` reads without removing.
        assert_eq!(log.last(), Some(PetError::TooFull));
        assert_eq!(log.get_vec().len(), 3);

        // `pop()` removes LIFO.
        assert_eq!(log.pop(), Some(PetError::TooFull));
        assert_eq!(log.last(), Some(PetError::TooTired));
        assert_eq!(log.pop(), Some(PetError::TooTired));
        assert_eq!(log.pop(), Some(PetError::Sleeping));
        assert_eq!(log.pop(), None);
        assert!(log.get_vec().is_empty());

        // `clear()` removes all entries.
        log.push(PetError::TooJoyous);
        log.push(PetError::Sleeping);
        assert_eq!(log.get_vec().len(), 2);
        log.clear();
        assert!(log.get_vec().is_empty());
        assert_eq!(log.last(), None);
        assert_eq!(log.pop(), None);
    }
}

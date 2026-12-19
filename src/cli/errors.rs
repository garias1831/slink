use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Debug)]
pub struct InvalidArgumentError {}

impl Display for InvalidArgumentError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "slink: invalid argument")
    }
}

impl Error for InvalidArgumentError {}

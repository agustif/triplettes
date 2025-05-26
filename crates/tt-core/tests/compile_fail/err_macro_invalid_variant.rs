use tt_core::{err, Error};

fn main() {
    // This should fail because NonExistentError is not a valid error variant
    let _e1 = err!(NonExistentError);
    
    // This should fail because InvalidTripleError needs a specific variant
    let _e2 = err!(InvalidTripleError);
    
    // This should fail because WrongErrorType is not a valid error type
    let _e3 = err!(WrongErrorType, SomeVariant);
    
    // This should fail because we're missing required parameters
    let _e4 = err!(InvalidEscape);
    
    // This should fail because InvalidCharacter needs a char parameter
    let _e5 = err!(InvalidEscape, InvalidCharacter);
}
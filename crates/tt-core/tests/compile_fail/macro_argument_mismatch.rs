use tt_core::{triple, err, bail};

fn main() {
    // triple! macro with wrong number of arguments
    let _t1 = triple!("subject", "predicate"); // Missing object
    let _t2 = triple!("subject"); // Missing predicate and object  
    let _t3 = triple!(); // Missing all arguments
    let _t4 = triple!("s", "p", "o", "extra"); // Too many arguments
    
    // err! macro with wrong argument patterns
    let _e1 = err!(); // Missing error type
    let _e2 = err!(InvalidTriple, TooManyArgs, ExtraArg); // Too many args
    
    // bail! macro with wrong usage
    bail!(); // Missing error
    bail!(InvalidTriple, TooMany, Arguments); // Wrong pattern
}

fn test_function() -> Result<(), tt_core::Error> {
    // bail! used outside function that returns Result
    bail!(InvalidTriple, EmptyLine);
    Ok(())
}

fn wrong_return_type() -> String {
    // bail! used in function with wrong return type
    bail!(InvalidTriple, EmptyLine);
}
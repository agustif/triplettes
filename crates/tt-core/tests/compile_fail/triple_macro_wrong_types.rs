use tt_core::triple;

fn main() {
    // This should fail because numbers don't automatically convert to the expected types
    let _t1 = triple!(123, 456, 789);
    
    // This should fail because Option<&str> doesn't implement Into<String>
    let _t2 = triple!(Some("subject"), None, "object");
    
    // This should fail because Vec<&str> doesn't implement Into<String>
    let _t3 = triple!(vec!["a", "b"], "predicate", "object");
    
    // This should fail because closures don't implement Into<String>
    let _t4 = triple!(|| "subject", "predicate", "object");
}
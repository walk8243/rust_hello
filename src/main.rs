mod array;
mod branch;
mod enumeration;
mod repeat;
mod types;
mod variable;

fn main() {
    variable::main();
    println!("");
    types::main();
    println!("");
    branch::main();
    println!("");
    repeat::main();
    println!("");
    array::main();
    println!("");
    enumeration::main();
}

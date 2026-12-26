fn main() {
    // In Rust, data types are divided into two categories:
    // 1. Scalar Types
    // 2. Compound Types

    // Scalar Types:
    // A scalar type represents a single value.

    // Rust has four primary scalar types:
    // 1. Integer
    // 2. Floating-point numbers
    // 3. Boolean
    // 4. Character

    // Integer Data Type:
    // An integer is a whole number without a fractional component.
    // Integers can be either signed or unsigned.

    let a: u32 = 45;
    // u32 represents an unsigned 32-bit integer which takes upto 32 bit space.
    // It can store only non-negative values (0 and positive numbers).
    // Its range is 0 to 4,294,967,295.

    println!("{a}");

    let b: i32 = -78;
    // i32 represents a signed 32-bit integer which takes upto 32 bit space.
    // It can store both negative and positive values, including zero.
    // Its range is -2,147,483,648 to 2,147,483,647.

    println!("{b}");

    //Floating point Data Type :
    //Floating point is a number with decimal points (ex :- 87.768), All floating types are signed.
    //In rust we can store floating point numbers with f32 & f64, which are 32 bits & 64 bits in size.
    //The default type is f64 because modern cpus, its speed is same as f32 but is capable of more precision.

    let c : f32 = 23.868;

    let d : f64 = 689.468;

    println!("{c}");
    println!("{d}");



}
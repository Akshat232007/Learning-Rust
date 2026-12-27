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

    //Numeric Operations : 

    let sum = 34 + 89;
    let difference = 903 - 90;
    let product = 45 * 7;
    let quotient = 45 / 4;
    let remainder = 42 % 8;

    println!("{sum}");
    println!("{difference}");
    println!("{product}");
    println!("{quotient}");
    println!("{remainder}");

    //Boolean Type : 
    //A bool datatype has only 2 value true and false
    let e : bool = true;
    let f : bool = false;

    //The Character type :
    let g : char = 'Z';
    let heart_eyed_cat = '😻';

    //Note that we specify char literals with single quotation marks, as opposed to string literals, which use double quotation mark
    // Rust’s char type is 4 bytes in size and represents a Unicode scalar value, which means it can represent a lot more than just ASCII. 
    //Unicode scalar values range from U+0000 to U+D7FF and U+E000 to U+10FFFF inclusive.

    //String: Rust book does not contain about string 
    //Defining a string.
    let str : &str = "HEllO WORLD";
    println!("{str}",);

    //----------------------------------------------------------------------------------------------------------------

    //Compound Types : 
    //Compound types can group multiple values into one type. Rust has two primitive compound types: tuples and arrays.

    //Tuple : 
    //A tuple is a general way of grouping together a number of values with a variety of types into one compound type. Tuples have a fixed length: Once declared, they cannot grow or shrink in size.
    //We create a tuple by writing a comma-separated list of values inside parentheses. Each position in the tuple has a type, and the types of the different values in the tuple don’t have to be the same.

    let tup : (i32, &str,f64) = (34,"568768",56.456789707);
    let tup2 = (23,"fsbofsfslfs",5435.44);
    
    //println!("{tup}"); This will not work. 
    //Because tuple is comsidered a single commpound element
    //To get the individual element out of the tuple, we can use pattern matching to destructe a tuple value, like this.
    let (x,y,z) = tup;

    //This method is called destructing because it breaks a single tuple into three parts.

    println!("The value of y is {y}");

    //We can access an element using a period(.).

    let first_element = tup2.0;
    let second_element = tup2.1;

    println!("First Element : {first_element}");
    println!("Second Element : {second_element}");

    //The tuple without a value in rust is known as UNIT.
    //The value and its type is being left empty in parenthesis.
}
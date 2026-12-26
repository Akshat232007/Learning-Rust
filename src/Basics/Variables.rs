fn main(){
    let apple_count = 5;
    // apple_count = 9; This will return an error because in rust variables are immutables until
    //we add mut before defining their name
    println!("The count of apple is {apple_count}");

    let mut banana_count = 10;
    banana_count = 12;
    // While building, you will get a warning message because you reassigned the value before using its previous value.
    println!("The count of banana is {banana_count}");

    //defining an constant variable
    //when you compile the program it give a waring stating that the name should be in uppercase.
    const PI_VALUE : f32 = 3.14;
    println!("The value of Pi is {PI_VALUE}");


    //Shadowing.
    //In Shadowing variables datatype can also be changed,
    //Where as in mut only data is allowed not its datatype.
    let x = 10;
    let x = x * 2;


    //Defining an inner scope.
    {
        let x = x * 10;
        println!("The value of inner scope x is : {x}")
    }
    println!("The value of x is : {x}")
}
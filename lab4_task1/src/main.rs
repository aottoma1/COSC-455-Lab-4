use std::io;
mod task2_3;

fn main() {
    println!("Welcome to Lab 4");
 

fn run(){
    //take user input and print it out
    println!("Enter your age:");
    let mut age = String::new();
    io::stdin().read_line(&mut age).expect("Failed to read line");
    println!("Enter your name");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to read line");

    
    println!("you're age is {}", age);

    //be able to use the user input
    let age: u8 = age.trim().parse().unwrap();
    if age >= 21{
        println!("You are legally allowed to drink alcohol");
    }else{
        let years_left = 21 - age;
        println!("You have {} years before you are legal", years_left);
    }
    
    //create a struct
 struct Person {
         name: String,
         age: u8,
    }

    //print out the contents of the struct and build a student based on previous input
    
    let customer = Person{
        name,
        age
        
    };

    println!("Hi {} \nYou are {}", customer.name, customer.age);


}
run();

    
    
}


use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|arg| arg == "--help") {
        print_help();
        return;
    }

    if args.iter().any(|arg| arg == "--carol") {
        twelve_days_of_christmas();
        return;
    }

    if args.iter().any(|arg| arg == "--fib") {
        let pos = args.iter().position( |x| x == "--fib" ).expect("Error");
        let n: u32 = args[pos + 1].trim().parse().expect("Fib: Invalid number (n)");
        println!("{}", fib_n(n));
        return;
    }
    
    if args.iter().any(|arg| arg == "--conv-f2c") {
        let pos = args.iter().position( |x| x == "--conv-f2c" ).expect("Error");
        let temp: f32 = args[pos + 1].trim().parse().expect("F2C: Invalid number (temp)");
        println!("{}", convert_temp_farenheit_to_celsius(temp));
        return;
    }

    if args.iter().any(|arg| arg == "--conv-c2f") {
        let pos = args.iter().position( |x| x == "--conv-c2f" ).expect("Error");
        let temp: f32 = args[pos + 1].trim().parse().expect("C2F: Invalid number (temp)");
        println!("{}", convert_temp_celsius_to_farenheit(temp));
        return;
    }

    print_help();
}

fn print_help() {
        println!("Collection of practice programs built with Rust -- Perpetually evolving");
        println!("USAGE: practice-collection [OPTION]");
        println!("Displays response from chosen function");
        println!("OPTIONS: ");
        println!("--help                                 Print this help page ");
        println!("--conv-f2c <number>                    Convert temperatures between Fahrenheit and Celsius.");
        println!("--conv-c2f <number>                    Convert temperatures between Celsius and Fahrenheit.");
        println!("--fib <n>                              Generate the nth Fibonacci number.");
        println!("--carol                                Print the lyrics to the Christmas carol “The Twelve Days of Christmas");
}

fn convert_temp_farenheit_to_celsius(f: f32) -> f32 {
    (f - 32.0) * 5.0/9.0
}

fn convert_temp_celsius_to_farenheit(f: f32) -> f32 {
    (f  * (9.0/5.0)) + 32.0
}

fn fib_n(n: u32) -> u32 {
    if n <= 1 {
        return n
    }

    fib_n(n - 1) + fib_n(n - 2)
}

fn twelve_days_of_christmas() {
    let gifts: [&str; 12] = [
        "A partridge in a pear tree",
        "Two turtle doves",
        "Three French hens",
        "Four calling birds",
        "Five golden rings",
        "Six geese a-laying",
        "Seven swans a-swimming",
        "Eight maids a-milking",
        "Nine ladies dancing",
        "Ten lords a-leaping",
        "Eleven pipers piping",
        "Twelve drummers drumming",
    ];

    for day in 1..=12 {
        println!("On the {} day of Christmas my true love gave to me: ", numbering_string(day));
       
        let day: usize = day.try_into().unwrap();

        print_gifts(&gifts, day)
    }

}

fn print_gifts(gifts: &[&str], pos: usize) {
    for gift in (1..pos).rev() {
        println!("{}", gifts[gift]);
    }

    if pos > 1 { print!("And ") }

    println!("{}\n", gifts[0]);
}

// We can also try using pattern matching here
fn numbering_string(n: u8) -> String {
   if n > 3 { return format!("{n}th"); } // Early return to reduce CPU cycles
   if n == 3 { return format!("{n}rd"); }
   if n == 2 { return format!("{n}nd"); }
   if n == 1 { return format!("{n}st"); }
   return format!("{n}th")
}

// Trying to be too clever, we already know the order of the gifts 
//fn return_position(arr: &[&str], element: &str) -> u8 {
//    let response: u8 = arr.iter().position( |&x| x == element )
//        .expect("Element does not exist")
//        .try_into()
//        .unwrap();
//    return response;
//}


#[cfg(test)]
mod tests {
    // 2. Import functions (including private ones) from main.rs
    use super::*;

    // 3. Mark individual test functions with #[test]
    #[test]
    fn test_convert_temp_farenheit_to_celsius() {
        assert_eq!(convert_temp_farenheit_to_celsius(50.0), 10.0);
    }

    #[test]
    fn test_convert_temp_celsius_to_farenheit() {
        assert_eq!(convert_temp_celsius_to_farenheit(10.0), 50.0);
    }

    #[test]
    fn test_fib_n() {
        assert_eq!(fib_n(4), 3);
        assert_eq!(fib_n(7), 13);
    }

    #[test]
    fn test_numbering_string() {
        let four = numbering_string(4);
        assert!(four.contains("4th"));

        let three = numbering_string(3);
        assert!(three.contains("3rd"));

        let two = numbering_string(2);
        assert!(two.contains("2nd"));

        let one = numbering_string(1);
        assert!(one.contains("1st"));

        let zero = numbering_string(0);
        assert!(
            zero.contains("0th"),
            "Expected 0th, got {zero}",
            );
    }

    //#[test]
    //fn test_return_position() {
    //    let arr: [&str; 3] = ["abc", "def", "ghi"];

    //    assert_eq!(return_position(&arr, "abc"), 0);
    //    assert_eq!(return_position(&arr, "def"), 1);
    //    assert_eq!(return_position(&arr, "ghi"), 2);
    //}
}

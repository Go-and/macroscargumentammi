//Пример 2: Макрос с аргументами
//Макрос print_result будет вычислять и печатать результат выражения.


macro_rules! print_result {
    // Этот макрос принимает выражение типа `expr` и печатает его вместе с результатом.
    ($expression:expr) => {
        println!("{:?} = {:?}", stringify!($expression), $expression);
    };
}

fn main() {
    print_result!(1 + 2);
    print_result!({
        let x = 3;
        x * x
    });
}

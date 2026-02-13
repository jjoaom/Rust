fn soma(a: i32, b: i32) -> i32{
    return a + b;
}

fn fib(n: u32) -> u32 {
    if n < 2 {
        return n;
    } else {
        return fib(n - 1) + fib(n - 2);
    }
}

fn notcompleted(){
    todo!();
}


fn main() {
    println!("Hello, world!");
    println!("Teste 1 2 3 ;");
    let teste = "joao";
    println!("Teste {}",teste);
    let num:i32 = 32;
    println!("x: {}",num);
    //tipos unsigned NUNCA sao negativos
    //para tipo positivo E negativo usar signed
    let tipo_signed:i32 = -32;
    let tipo_unsigned:u32 = 23;
    println!("{} - {}",tipo_signed,tipo_unsigned,);
    println!("{} + {} = {}",3,12,soma(3,12));

    let n = 3;
    println!("fib({n}) = {}", fib(n));


    let x = 1;
    match x {
        1 => println!("um"),
        10 => println!("dez"),
        _ => println!("outro num"),
    };

    let mut y = 10;
    while y <= 10{
        y = y + 1;
    }
    dbg!(y);

    for a in 1..3{
        dbg!(a);
    }
    for b in [1,3,5,7,9]{
        dbg!(b);
    }
    //a estrutura loop vai para sempre ate ter um break
    let mut i = 0;
    loop{
        i += 1;
        dbg!(i);
        if i > 6{
            break;
        }
        if i % 2 == 0{
            continue;
        }
    }

}
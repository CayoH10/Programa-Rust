use std::io;
fn main () {
    let mut entrada = String::new();

    println!("Diga seu nome:");
    io::stdin().read_line(&mut entrada).expect("Erro");
    println!("Olá,{}. Seja bem vindo!", entrada.trim());
    entrada.clear();

    println!("Digite o primeiro número inteiro:");
    io::stdin().read_line(&mut entrada).expect("Erro ao ler");

    let num1: i32 = entrada.trim().parse().expect("Número inválido");

    entrada.clear();
    
    println!("Digite o segundo número inteiro:");
    io::stdin().read_line(&mut entrada).expect("Erro ao ler");

    let num2: i32 = entrada.trim().parse().expect("Número inválido");

    entrada.clear();

    println!("Soma dos valores: {}", num1 + num2);
    println!("Subtração dos valores: {}", num1 - num2);
    println!("Multiplicação dos valores: {}", num1 * num2);

    if num2 != 0 {
        println!("Divisão dos valores: {}", num1 as f32 / num2 as f32);
    } else {
        println!("Divisão por 0 é impossível");
    }

    println!("Digite o próximo número");
    io::stdin().read_line(&mut entrada).expect("Erro ao ler");
    
    let num3: i32 = entrada.trim().parse().expect("Número inválido");

    entrada.clear();

    if num3 > 0 {
        println!("Este número é positivo");
    } else if num3 < 0 {
        println!("Este número é negativo");
    } else {
        println!("Este numero é zero");
    }

    if num3 % 2 == 0 {
        println!("Este número é par");
    } else {
        println!("Este número é ímpar");
    }

    println!("Digite o número da tabuada:");
    io::stdin().read_line(&mut entrada).expect("Erro de leitura");
    let n: i32 = entrada.trim().parse().expect("Número inválido");
    entrada.clear();

    println!("Até qual número deseja a tabuada ?");
    io::stdin().read_line(&mut entrada).expect("Erro de leitura");
    let limite: i32 = entrada.trim().parse().expect("Erro de leitura");

    entrada.clear();

    for i in 1..=limite {
        println!("{} x {} = {}", n, i, n * i);

    }
    
    let mut numeros: Vec<i32> = Vec::new();
    
    for i in 1..=5 {
        println!("Digite o {}° número:", i);
        io::stdin().read_line(&mut entrada).expect("Erro de leitura");
        numeros.push(entrada.trim().parse().expect("Erro"));
        entrada.clear();
    }

    let maior = *numeros.iter().max().unwrap();

    let menor = *numeros.iter().min().unwrap();

    let soma: i32 = numeros.iter().sum();
    let media = soma as f32 / numeros.len() as f32;

    numeros.sort();

    let mediana = numeros[2];

    println!("Maior número: {}", maior);
    println!("Menor número: {}", menor);
    println!("Média: {}", media);
    println!("Mediana: {}", mediana);

}

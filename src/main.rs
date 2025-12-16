// Aqui criamos a função saudacao() para chamarmos um Hello, World!.
fn saudacao() 
{
    println!("Hello, World");
    println!("Olá, Mundo");
}

// Aqui a gente cria uma função com parametros pré-definidos, Ex: x + z, aqui criamos um parametro de Soma. 
fn soma(x:i32, z:i32) -> i32//Nota: esse i32 na frente do x é para definir o numero inteiro com 32 bits
{
    x + z
}

// Aqui criamos uma Array funcion, de multiplicação de 2 pré-definida. 
fn double(x:i32) -> i32
{
    x * 2
}

// A fn main() é a função principal, a função que vai chamar todas as outras funções
fn main() 
{
    saudacao(); // Hello, World!
    let result = soma(15, 20);
    println!("Seu resultado da Soma é: {}", result); // Retornará o valor 35
    let resultado = double(10); // Multiplicará o valor em 2 vezes: 20
    println!("Seu resultado da Multiplicação é: {}", resultado); // Irá printar o resultado da multiplicação
}
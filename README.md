# 🦀 Mini Projeto em Rust — Funções

Este mini projeto em **Rust** tem como objetivo apresentar, de forma simples e didática, o uso de **funções**, **parâmetros**, **retorno de valores** e a função principal `main`.

Ele é ideal para quem está começando em Rust e quer entender como organizar o código em funções reutilizáveis.

---

## 📌 Objetivos do Projeto

* Compreender como declarar funções em Rust
* Utilizar funções sem retorno
* Utilizar funções com parâmetros
* Retornar valores de funções
* Chamar funções a partir da função `main`

---

## 📂 Estrutura do Código

O projeto é composto por um único arquivo principal:

```
src/
 └── main.rs
```

---

## 🧠 Explicação das Funções

### 🔹 Função `saudacao()`

```rust
fn saudacao() {
    println!("Hello, World");
    println!("Olá, Mundo");
}
```

* Não recebe parâmetros
* Não retorna valores
* Apenas imprime mensagens no terminal

---

### 🔹 Função `soma(x, z)`

```rust
fn soma(x: i32, z: i32) -> i32 {
    x + z
}
```

* Recebe dois números inteiros de 32 bits (`i32`)
* Retorna a soma dos valores
* Em Rust, o último valor da função é retornado automaticamente (sem `return`)

---

### 🔹 Função `double(x)`

```rust
fn double(x: i32) -> i32 {
    x * 2
}
```

* Recebe um número inteiro
* Retorna o valor multiplicado por 2

---

### 🔹 Função `main()`

```rust
fn main() {
    saudacao();

    let result = soma(15, 20);
    println!("Seu resultado da Soma é: {}", result);

    let resultado = double(10);
    println!("Seu resultado da Multiplicação é: {}", resultado);
}
```

* Função principal do programa
* Responsável por executar todas as outras funções
* Exibe os resultados no terminal

---

## ▶️ Como Executar o Projeto

1. Certifique-se de ter o Rust instalado:

   ```bash
   rustc --version
   ```

2. Crie um novo projeto:

   ```bash
   cargo new mini_projeto_funcoes
   ```

3. Substitua o conteúdo do arquivo `src/main.rs` pelo código deste projeto

4. Execute:

   ```bash
   cargo run
   ```

---

## 🖨️ Saída Esperada

```
Hello, World
Olá, Mundo
Seu resultado da Soma é: 35
Seu resultado da Multiplicação é: 20
```

---

## 🚀 Próximos Passos

* Criar funções com `if` e `else`
* Usar funções com `bool`
* Trabalhar com `match`
* Separar funções em módulos (`mod`)

---

## 📚 Conclusão

Este mini projeto demonstra como **funções tornam o código mais organizado, reutilizável e legível em Rust**. Dominar esse conceito é essencial para avançar na linguagem.

Bons estudos e feliz codificação! 🦀🔥

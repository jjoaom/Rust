# 🦀 Rust Cheatsheet

## Variáveis

```rust
let x = 5;              // imutável
let mut y = 10;         // mutável
const MAX: u32 = 100;   // constante
```

## Tipos de Dados

```rust
// Inteiros
let a: i32 = -42;
let b: u32 = 42;

// Ponto flutuante
let c: f64 = 3.14;

// Booleano
let d: bool = true;

// Caractere
let e: char = '🦀';

// String
let s1: &str = "slice";
let s2: String = String::from("owned");
```

## Funções

```rust
fn soma(a: i32, b: i32) -> i32 {
    a + b  // sem ponto e vírgula = retorno
}

fn print_mensagem() {
    println!("Olá!");
}
```

## Controle de Fluxo

```rust
// If
if x > 5 {
    println!("maior");
} else {
    println!("menor ou igual");
}

// Loop
loop {
    break;
}

// While
while x < 10 {
    x += 1;
}

// For
for i in 0..5 {
    println!("{}", i);
}
```

## Match

```rust
match valor {
    1 => println!("um"),
    2 => println!("dois"),
    _ => println!("outro"),
}
```

## Structs

```rust
struct Pessoa {
    nome: String,
    idade: u32,
}

impl Pessoa {
    fn new(nome: String, idade: u32) -> Self {
        Pessoa { nome, idade }
    }
    
    fn apresentar(&self) {
        println!("Olá, sou {} e tenho {} anos", self.nome, self.idade);
    }
}
```

## Enums

```rust
enum Estado {
    Ativo,
    Inativo,
    Pendente,
}

// Option
let algum_numero: Option<i32> = Some(5);
let nenhum_numero: Option<i32> = None;

// Result
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Divisão por zero"))
    } else {
        Ok(a / b)
    }
}
```

## Ownership

```rust
// Move
let s1 = String::from("hello");
let s2 = s1;  // s1 não é mais válido

// Clone
let s3 = s2.clone();  // s2 e s3 são válidos

// Borrowing
let s4 = String::from("hello");
let len = calcula_tamanho(&s4);  // empresta s4
// s4 ainda é válido

fn calcula_tamanho(s: &String) -> usize {
    s.len()
}
```

## Vectors

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
v.push(2);

let v2 = vec![1, 2, 3, 4, 5];

for i in &v2 {
    println!("{}", i);
}
```

## HashMap

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

let score = scores.get("Blue");
```

## Traits

```rust
trait Resumo {
    fn resumir(&self) -> String;
}

struct Artigo {
    titulo: String,
}

impl Resumo for Artigo {
    fn resumir(&self) -> String {
        format!("Artigo: {}", self.titulo)
    }
}
```

## Macros Úteis

```rust
println!("texto com {}", variavel);
format!("criar {}", string);
vec![1, 2, 3];
panic!("erro fatal");
assert_eq!(a, b);
```

## Comandos Cargo

```bash
cargo new projeto        # Novo projeto
cargo build             # Compilar
cargo run               # Compilar e executar
cargo test              # Executar testes
cargo check             # Verificar sem compilar
cargo fmt               # Formatar código
cargo clippy            # Linter avançado
cargo doc --open        # Gerar e abrir documentação
```

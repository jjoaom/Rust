# 📁 Projetos Rust

Esta pasta contém projetos completos em Rust, organizados por complexidade e área de foco.

## Projetos Disponíveis

### 1. Hello World
- **Descrição**: Primeiro projeto em Rust, demonstrando sintaxe básica
- **Conceitos**: println!, variáveis, tipos básicos
- **Como executar**: `cd hello_world && cargo run`

## Como Criar um Novo Projeto

```bash
cargo new nome_do_projeto
cd nome_do_projeto
cargo run
```

## Estrutura de um Projeto Cargo

```
projeto/
├── Cargo.toml       # Arquivo de configuração e dependências
├── src/
│   └── main.rs      # Arquivo principal
└── target/          # Diretório de build (gerado automaticamente)
```

## Comandos Úteis

- `cargo new <nome>` - Criar novo projeto
- `cargo build` - Compilar o projeto
- `cargo run` - Compilar e executar
- `cargo test` - Executar testes
- `cargo check` - Verificar o código sem compilar
- `cargo clean` - Limpar arquivos de build

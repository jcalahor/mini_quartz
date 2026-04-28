# mini_quartz

A Rust-based reactive computation framework with DAG (Directed Acyclic Graph) dependency tracking, inspired by financial modeling systems.

## Overview

mini_quartz provides a powerful macro-based system for defining structs with computed fields that automatically track dependencies and propagate changes efficiently through a directed acyclic graph.

## Features

- **Reactive Computation**: Automatically propagate changes through dependent fields
- **DAG-based Dependency Tracking**: Efficient incremental computation using topological sorting
- **Macro-based DSL**: Clean, declarative syntax for defining reactive structs
- **JSON Integration**: Built-in factory pattern for creating instances from JSON payloads
- **Type-safe Expression Parsing**: Runtime expression evaluation with compile-time safety

## Project Structure

- **dag/**: Core library with DAG engine, expression parser, and reactive macros
- **dag_app/**: Example application demonstrating the StockFactory and reactive Stock struct

## Getting Started

```rust
use dag::quartz_struct;

quartz_struct! {
    struct Stock {
        price: f32,
        qty: f32;

        position = "price * qty + 10",
        sum      = "price + qty",
        diff     = "price - qty",
        total    = "(price + qty) * 10"
    }
}

fn main() {
    let mut stock = Stock::new();
    stock.price(10.0);
    stock.qty(5.0);
    
    println!("position = {}", stock.position()); // 60
    println!("total = {}", stock.total());       // 150
}
```

## StockFactory

Create multiple Stock instances from JSON payloads:

```rust
let json_payloads = vec![
    r#"{"price": 100.5, "qty": 10.0}"#,
    r#"{"price": 50.25, "qty": 20.5}"#,
];

let stocks = StockFactory::from_json_payloads(json_payloads)?;
```

## Building

```bash
cd dag_app
cargo build
cargo run
```

## License

MIT

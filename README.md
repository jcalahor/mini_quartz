# mini_quartz

A Rust-based reactive computation framework with DAG (Directed Acyclic Graph) dependency tracking, inspired by financial modeling systems.

## Overview

mini_quartz provides a powerful macro-based system for defining structs with computed fields that automatically track dependencies and propagate changes efficiently through a directed acyclic graph.

## Features

- **Reactive Computation**: Automatically propagate changes through dependent fields
- **DAG-based Dependency Tracking**: Efficient incremental computation using topological sorting
- **Macro-based DSL**: Clean, declarative syntax for defining reactive structs
- **Event Broadcasting**: Tokio-based broadcast channel for real-time change notifications
- **Stock Registry**: Manage multiple stocks with HashMap-based registry and event system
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

## Reactive Stock Registry with Event Broadcasting

The `quartz_struct!` macro automatically generates **three structures**:

1. **Stock** - Base struct with reactive computation
2. **StockRegistry** - Manages multiple stocks with event broadcasting
3. **StockFactory** - Loads stocks from JSON with snapshot support

### Key Features

✅ **Silent Bulk Loading** - Factory disables events during JSON loading  
✅ **Snapshot Broadcasting** - New subscribers receive complete state snapshot  
✅ **Individual Change Events** - Real-time updates for each field change  
✅ **Multiple Subscribers** - Concurrent event listeners supported

### Creating a Registry

```rust
// Create with default capacity (100 events)
let mut registry = StockRegistry::new();

// Create with custom capacity
let mut registry = StockRegistry::with_capacity(1000);
```

### Managing Stocks

```rust
// Create and add stocks to registry
let stock1_id = registry.create_stock();
let stock2_id = registry.create_stock();

// Or add an existing stock
let stock = Stock::new();
let stock_id = registry.add_stock(stock);

// Get stock count and IDs
println!("Total stocks: {}", registry.stock_count());
println!("Stock IDs: {:?}", registry.stock_ids());
```

### Event Broadcasting

```rust
#[tokio::main]
async fn main() {
    let mut registry = StockRegistry::new();
    
    // Subscribe to change events
    let mut subscriber = registry.subscribe();
    
    // Spawn event listener
    tokio::spawn(async move {
        while let Ok(change) = subscriber.recv().await {
            println!("Stock {} - {} changed to {}", 
                change.id, change.key, change.value);
        }
    });
    
    // Create stocks
    let stock_id = registry.create_stock();
    
    // Updates automatically broadcast events
    registry.set_price(stock_id, 100.0);
    registry.set_qty(stock_id, 10.0);
    
    // Read computed values
    if let Some(position) = registry.get_position(stock_id) {
        println!("Position: {}", position);
    }
}
```

### Generated Registry API

For each stock defined with `quartz_struct!`, the following are generated:

**Stock Management:**
- `create_stock()` - Create and add a new stock
- `add_stock(stock)` - Add existing stock
- `remove_stock(id)` - Remove stock by ID
- `get_stock(id)` - Get reference to stock
- `stock_ids()` - Get all stock IDs
- `stock_count()` - Get total stock count

**Event System:**
- `subscribe()` - Get event receiver
- `subscriber_count()` - Get active subscriber count

**Field Setters** (auto-broadcast events):
- `set_price(id, value)` - Set price and broadcast changes
- `set_qty(id, value)` - Set quantity and broadcast changes

**Field Getters:**
- `get_position(id)` - Get computed position
- `get_sum(id)` - Get computed sum
- `get_diff(id)` - Get computed diff
- `get_total(id)` - Get computed total

### Change Event Structure

```rust
#[derive(Debug, Clone, Copy)]
pub struct Change {
    pub id: uuid::Uuid,    // Stock UUID
    pub key: &'static str, // Field name that changed
    pub value: f32,        // New value
}
```

### How It Works

1. Registry holds stocks in a `HashMap<UUID, Stock>`
2. Single broadcast channel shared across all stocks
3. Setter methods update the stock AND broadcast changes
4. Multiple subscribers can listen concurrently
5. Events include both input and computed field changes (DAG propagation)

## StockFactory with Snapshot Loading

The auto-generated `StockFactory` provides efficient bulk loading with snapshot support:

### Bulk Loading Pattern

```rust
#[tokio::main]
async fn main() {
    let mut registry = StockRegistry::new();
    
    // Subscribe to snapshots BEFORE loading
    let mut snapshot_sub = registry.subscribe_snapshots();
    
    // Spawn task to receive snapshot
    tokio::spawn(async move {
        if let Ok(snapshots) = snapshot_sub.recv().await {
            for snap in snapshots {
                println!("Stock: price={}, qty={}, position={}", 
                    snap.price, snap.qty, snap.position);
            }
        }
    });
    
    // Load stocks from JSON - NO individual events fired
    let json = vec![
        r#"{"price": 100.5, "qty": 10.0}"#,
        r#"{"price": 50.25, "qty": 20.5}"#,
    ];
    
    StockFactory::load_from_json(&mut registry, json)?;
    // After loading completes, snapshot is sent to all subscribers
}
```

### How Snapshot Loading Works

1. **Broadcasting Disabled** - Factory disables event broadcasting before loading
2. **Bulk Load** - Stocks are created and added to registry without firing events
3. **Broadcasting Re-enabled** - Event system is turned back on
4. **Snapshot Sent** - Complete state snapshot broadcast to all snapshot subscribers
5. **Future Changes** - Individual change events fire normally after loading

### Subscribe with Snapshot

Get both current state and future updates:

```rust
// Get snapshot immediately + subscribe to changes
let (mut change_receiver, snapshot) = registry.subscribe_with_snapshot();

// Process current state
for stock_snap in snapshot {
    println!("Initial: {:?}", stock_snap);
}

// Listen for future changes
tokio::spawn(async move {
    while let Ok(change) = change_receiver.recv().await {
        println!("Update: {:?}", change);
    }
});
```

### StockSnapshot Structure

```rust
#[derive(Debug, Clone)]
pub struct StockSnapshot {
    pub id: uuid::Uuid,
    pub price: f32,
    pub qty: f32,
    pub position: f32,
    pub sum: f32,
    pub diff: f32,
    pub total: f32,
}
```

### Broadcasting Control

Manually control event broadcasting:

```rust
// Disable broadcasting for bulk updates
registry.disable_broadcasting();

// Make changes without firing events
registry.set_price(id1, 100.0);
registry.set_price(id2, 200.0);
registry.set_price(id3, 300.0);

// Re-enable and send snapshot
registry.enable_broadcasting();
let snapshot = registry.get_snapshots();
// Send snapshot to subscribers manually if needed
```

### Generated Factory API

**Loading Methods:**
- `load_from_json(registry, json_strings)` - Load from JSON string slices
- `load_from_json_values(registry, json_values)` - Load from serde_json::Value objects

**Registry Snapshot Methods:**
- `get_snapshots()` - Get current snapshot of all stocks
- `subscribe_snapshots()` - Subscribe to snapshot channel
- `subscribe_with_snapshot()` - Get snapshot + subscribe to changes
- `enable_broadcasting()` / `disable_broadcasting()` - Control event firing

## Building

```bash
cd dag_app
cargo build
cargo run
```

## License

MIT

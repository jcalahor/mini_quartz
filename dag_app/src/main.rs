use dag::quartz_struct;
use serde::Deserialize;
use serde_json::Value;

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

#[derive(Debug, Deserialize)]
struct StockPayload {
    price: f32,
    qty: f32,
}

struct StockFactory;

impl StockFactory {
    /// Creates a vector of Stock instances from JSON payloads
    /// Each JSON payload should contain at minimum "price" and "qty" fields
    pub fn from_json_payloads(json_payloads: Vec<&str>) -> Result<Vec<Stock>, serde_json::Error> {
        let mut stocks = Vec::new();
        
        for json_str in json_payloads {
            let payload: StockPayload = serde_json::from_str(json_str)?;
            let mut stock = Stock::new();
            stock.price(payload.price);
            stock.qty(payload.qty);
            stocks.push(stock);
        }
        
        Ok(stocks)
    }
    
    /// Alternative: Creates a vector of Stock instances from serde_json::Value objects
    #[allow(dead_code)]
    pub fn from_json_values(json_values: Vec<Value>) -> Result<Vec<Stock>, serde_json::Error> {
        let mut stocks = Vec::new();
        
        for json_value in json_values {
            let payload: StockPayload = serde_json::from_value(json_value)?;
            let mut stock = Stock::new();
            stock.price(payload.price);
            stock.qty(payload.qty);
            stocks.push(stock);
        }
        
        Ok(stocks)
    }
}

fn main() {
    println!("=== Original Stock Example ===");
    let mut stock = Stock::new();

    // set inputs
    let changes = stock.price(10.0);
    println!("changes = {:?}", changes);

    let changes = stock.qty(5.0);
    println!("changes = {:?}", changes);

    // read computed fields
    println!("position = {}", stock.position()); // 50
    println!("sum      = {}", stock.sum()); // 15
    println!("diff     = {}", stock.diff()); // 5
    println!("total    = {}", stock.total()); // 150

    println!("\n=== StockFactory Example ===");
    
    // Example JSON payloads with price and qty
    let json_payloads = vec![
        r#"{"price": 100.5, "qty": 10.0}"#,
        r#"{"price": 50.25, "qty": 20.5}"#,
        r#"{"price": 75.0, "qty": 15.0}"#,
    ];
    
    // Create stocks from JSON payloads
    match StockFactory::from_json_payloads(json_payloads) {
        Ok(stocks) => {
            println!("Created {} stocks from JSON payloads:", stocks.len());
            for (i, stock) in stocks.iter().enumerate() {
                println!("\nStock {:?} -> {}", stock, i + 1);
                println!("  position = {}", stock.position());
                println!("  sum      = {}", stock.sum());
                println!("  diff     = {}", stock.diff());
                println!("  total    = {}", stock.total());
            }
        }
        Err(e) => eprintln!("Error creating stocks: {}", e),
    }
}

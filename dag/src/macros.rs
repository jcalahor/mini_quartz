#[macro_export]
macro_rules! quartz_struct {
    (
        struct $name:ident {
            $($field:ident : $fty:ty),* $(,)?
            ;

            $($target:ident = $expr:literal),* $(,)?
        }
    ) => {
        // 🔹 Base struct without event broadcasting
        pub struct $name {
            id: uuid::Uuid,
            engine: $crate::Engine,
        }

        impl $name {
            pub fn new() -> Self {
                let mut formulas = std::collections::HashMap::new();

                $(
                    formulas.insert(
                        stringify!($target),
                        $crate::Parser::new($expr).parse_expr()
                    );
                )*

                Self {
                    id: uuid::Uuid::new_v4(),
                    engine: $crate::Engine::new(formulas),
                }
            }

            pub fn id(&self) -> uuid::Uuid {
                self.id
            }

            // 🔹 setters → inject UUID here
            $(
                pub fn $field(&mut self, value: $fty) -> Vec<$crate::Change> {
                    let raw = self.engine.set(stringify!($field), value as f32);

                    raw.into_iter()
                        .map(|c| $crate::Change {
                            id: self.id,
                            key: c.key,
                            value: c.value,
                        })
                        .collect()
                }
            )*

            // 🔹 getters
            $(
                pub fn $target(&self) -> f32 {
                    self.engine.get(stringify!($target))
                }
            )*
        }

         // 🔥 Custom Debug implementation
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let mut ds = f.debug_struct(stringify!($name));

                ds.field("id", &self.id);

                // input fields
                $(
                    ds.field(stringify!($field), &self.engine.get(stringify!($field)));
                )*

                // computed fields
                $(
                    ds.field(stringify!($target), &self.engine.get(stringify!($target)));
                )*

                ds.finish()
            }
        }

        // 🔥 Snapshot struct containing all stock fields
        paste::paste! {
            #[derive(Debug, Clone)]
            pub struct [<$name Snapshot>] {
                pub id: uuid::Uuid,
                $(
                    pub $field: f32,
                )*
                $(
                    pub $target: f32,
                )*
            }
        }

        // 🔥 Registry that manages multiple stocks with event broadcasting
        paste::paste! {
            pub struct [<$name Registry>] {
                stocks: std::collections::HashMap<uuid::Uuid, $name>,
                event_tx: tokio::sync::broadcast::Sender<$crate::Change>,
                snapshot_tx: tokio::sync::broadcast::Sender<Vec<[<$name Snapshot>]>>,
                broadcasting_enabled: bool,
            }

            impl [<$name Registry>] {
                pub fn new() -> Self {
                    Self::with_capacity(100)
                }

                pub fn with_capacity(capacity: usize) -> Self {
                    let (event_tx, _) = tokio::sync::broadcast::channel(capacity);
                    let (snapshot_tx, _) = tokio::sync::broadcast::channel(capacity);

                    Self {
                        stocks: std::collections::HashMap::new(),
                        event_tx,
                        snapshot_tx,
                        broadcasting_enabled: true,
                    }
                }

                /// Enable event broadcasting (enabled by default)
                pub fn enable_broadcasting(&mut self) {
                    self.broadcasting_enabled = true;
                }

                /// Disable event broadcasting (useful during bulk loading)
                pub fn disable_broadcasting(&mut self) {
                    self.broadcasting_enabled = false;
                }

                /// Check if broadcasting is enabled
                pub fn is_broadcasting_enabled(&self) -> bool {
                    self.broadcasting_enabled
                }

                /// Create a snapshot of a single stock
                fn create_snapshot(&self, stock: &$name) -> [<$name Snapshot>] {
                    [<$name Snapshot>] {
                        id: stock.id(),
                        $(
                            $field: stock.engine.get(stringify!($field)),
                        )*
                        $(
                            $target: stock.$target(),
                        )*
                    }
                }

                /// Get snapshots of all stocks
                pub fn get_snapshots(&self) -> Vec<[<$name Snapshot>]> {
                    self.stocks.values()
                        .map(|stock| self.create_snapshot(stock))
                        .collect()
                }

                /// Subscribe to change events and immediately receive current snapshot
                pub fn subscribe_with_snapshot(&self) -> (
                    tokio::sync::broadcast::Receiver<$crate::Change>,
                    Vec<[<$name Snapshot>]>
                ) {
                    let receiver = self.event_tx.subscribe();
                    let snapshot = self.get_snapshots();
                    (receiver, snapshot)
                }

                /// Subscribe to snapshots (sent when new subscribers join)
                pub fn subscribe_snapshots(&self) -> tokio::sync::broadcast::Receiver<Vec<[<$name Snapshot>]>> {
                    self.snapshot_tx.subscribe()
                }

                /// Add a new stock to the registry
                pub fn add_stock(&mut self, stock: $name) -> uuid::Uuid {
                    let id = stock.id();
                    self.stocks.insert(id, stock);
                    id
                }

                /// Create and add a new stock to the registry
                pub fn create_stock(&mut self) -> uuid::Uuid {
                    let stock = $name::new();
                    self.add_stock(stock)
                }

                /// Remove a stock from the registry
                pub fn remove_stock(&mut self, id: uuid::Uuid) -> Option<$name> {
                    self.stocks.remove(&id)
                }

                /// Get a reference to a stock by ID
                pub fn get_stock(&self, id: uuid::Uuid) -> Option<&$name> {
                    self.stocks.get(&id)
                }

                /// Get all stock IDs
                pub fn stock_ids(&self) -> Vec<uuid::Uuid> {
                    self.stocks.keys().copied().collect()
                }

                /// Get the number of stocks in the registry
                pub fn stock_count(&self) -> usize {
                    self.stocks.len()
                }

                /// Subscribe to change events from any stock
                pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<$crate::Change> {
                    self.event_tx.subscribe()
                }

                /// Get the number of active subscribers
                pub fn subscriber_count(&self) -> usize {
                    self.event_tx.receiver_count()
                }

                // 🔹 Setters that work on a specific stock by ID and broadcast changes
                $(
                    pub fn [<set_ $field>](&mut self, id: uuid::Uuid, value: $fty) -> Option<Vec<$crate::Change>> {
                        if let Some(stock) = self.stocks.get_mut(&id) {
                            let changes = stock.$field(value);

                            // Only broadcast if broadcasting is enabled
                            if self.broadcasting_enabled {
                                for change in &changes {
                                    let _ = self.event_tx.send($crate::Change {
                                        id: change.id,
                                        key: change.key,
                                        value: change.value,
                                    });
                                }
                            }

                            Some(changes)
                        } else {
                            None
                        }
                    }
                )*

                // 🔹 Getters that read from a specific stock by ID
                $(
                    pub fn [<get_ $target>](&self, id: uuid::Uuid) -> Option<f32> {
                        self.stocks.get(&id).map(|stock| stock.$target())
                    }
                )*
            }

            // 🔥 Custom Debug implementation for Registry
            impl std::fmt::Debug for [<$name Registry>] {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    let mut ds = f.debug_struct(stringify!([<$name Registry>]));

                    ds.field("stock_count", &self.stocks.len());
                    ds.field("subscribers", &self.subscriber_count());
                    ds.field("stocks", &self.stocks);

                    ds.finish()
                }
            }

            // 🔥 Factory for loading stocks from JSON with snapshot support
            pub struct [<$name Factory>];

            impl [<$name Factory>] {
                /// Load stocks into registry from JSON payloads without broadcasting events
                /// After loading, enables broadcasting and sends snapshot to all subscribers
                pub fn load_from_json(
                    registry: &mut [<$name Registry>],
                    json_payloads: Vec<&str>
                ) -> Result<Vec<uuid::Uuid>, serde_json::Error> {
                    // Disable broadcasting during bulk load
                    registry.disable_broadcasting();

                    let mut stock_ids = Vec::new();

                    for json_str in json_payloads {
                        let value: serde_json::Value = serde_json::from_str(json_str)?;
                        let mut stock = $name::new();

                        // Set each field from JSON
                        $(
                            if let Some(field_value) = value.get(stringify!($field)) {
                                if let Some(v) = field_value.as_f64() {
                                    stock.$field(v as $fty);
                                }
                            }
                        )*

                        let id = registry.add_stock(stock);
                        stock_ids.push(id);
                    }

                    // Re-enable broadcasting
                    registry.enable_broadcasting();

                    // Send snapshot to all snapshot subscribers
                    let snapshot = registry.get_snapshots();
                    let _ = registry.snapshot_tx.send(snapshot);

                    Ok(stock_ids)
                }

                /// Load stocks from serde_json::Value objects
                pub fn load_from_json_values(
                    registry: &mut [<$name Registry>],
                    json_values: Vec<serde_json::Value>
                ) -> Result<Vec<uuid::Uuid>, serde_json::Error> {
                    // Disable broadcasting during bulk load
                    registry.disable_broadcasting();

                    let mut stock_ids = Vec::new();

                    for value in json_values {
                        let mut stock = $name::new();

                        // Set each field from JSON
                        $(
                            if let Some(field_value) = value.get(stringify!($field)) {
                                if let Some(v) = field_value.as_f64() {
                                    stock.$field(v as $fty);
                                }
                            }
                        )*

                        let id = registry.add_stock(stock);
                        stock_ids.push(id);
                    }

                    // Re-enable broadcasting
                    registry.enable_broadcasting();

                    // Send snapshot to all snapshot subscribers
                    let snapshot = registry.get_snapshots();
                    let _ = registry.snapshot_tx.send(snapshot);

                    Ok(stock_ids)
                }
            }
        }
    };
}

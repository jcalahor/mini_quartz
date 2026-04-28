#[macro_export]
macro_rules! quartz_struct {
    (
        struct $name:ident {
            $($field:ident : $fty:ty),* $(,)?
            ;

            $($target:ident = $expr:literal),* $(,)?
        }
    ) => {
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
    };
}
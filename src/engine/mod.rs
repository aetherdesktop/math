/// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
/// SPDX-License-Identifier: GPL-3.0-or-later
pub mod history;
pub mod modes;
pub mod operation;
pub mod parser;

use operation::{Add, Divide, Multiply, Operation, Subtract};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug)]
pub struct OperationRegistry {
    operations: HashMap<String, Arc<dyn Operation>>,
}

impl OperationRegistry {
    #[must_use]
    pub fn new() -> Self {
        let mut registry = Self {
            operations: HashMap::new(),
        };

        registry.register(Add);
        registry.register(Subtract);
        registry.register(Multiply);
        registry.register(Divide);

        registry
    }

    pub fn register<O: Operation + 'static>(&mut self, op: O) {
        self.operations
            .insert(op.symbol().to_string(), Arc::new(op));
    }

    #[must_use]
    pub fn get(&self, symbol: &str) -> Option<Arc<dyn Operation>> {
        self.operations.get(symbol).cloned()
    }

    #[must_use]
    pub fn operations(&self) -> &HashMap<String, Arc<dyn Operation>> {
        &self.operations
    }
}

impl Default for OperationRegistry {
    fn default() -> Self {
        Self::new()
    }
}

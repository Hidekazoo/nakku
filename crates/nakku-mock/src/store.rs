use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct MockStore {
    response: Arc<RwLock<String>>,
}

impl MockStore {
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            response: Arc::new(RwLock::new(initial.into())),
        }
    }

    pub fn get(&self) -> String {
        self.response.read().expect("lock poisoned").clone()
    }

    pub fn set(&self, body: impl Into<String>) {
        *self.response.write().expect("lock poisoned") = body.into();
    }
}

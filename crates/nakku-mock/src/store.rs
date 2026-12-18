use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockRoute {
    pub method: String,
    pub path: String,
    pub status: u16,
    pub body: String,
}

#[derive(Clone, Default)]
pub struct MockStore {
    routes: Arc<RwLock<Vec<MockRoute>>>,
}

impl MockStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn upsert(&self, mut route: MockRoute) {
        route.method = route.method.to_ascii_uppercase();
        let mut routes = self.routes.write().expect("lock poisoned");
        if let Some(existing) = routes
            .iter_mut()
            .find(|r| r.method == route.method && r.path == route.path)
        {
            *existing = route;
        } else {
            routes.push(route);
        }
    }

    pub fn find(&self, method: &str, path: &str) -> Option<MockRoute> {
        let method = method.to_ascii_uppercase();
        self.routes
            .read()
            .expect("lock poisoned")
            .iter()
            .find(|r| r.method == method && r.path == path)
            .cloned()
    }

    pub fn list(&self) -> Vec<MockRoute> {
        self.routes.read().expect("lock poisoned").clone()
    }

    pub fn remove(&self, method: &str, path: &str) {
        let method = method.to_ascii_uppercase();
        self.routes
            .write()
            .expect("lock poisoned")
            .retain(|r| !(r.method == method && r.path == path));
    }
    // pub fn new(initial: impl Into<String>) -> Self {
    //     Self {
    //         response: Arc::new(RwLock::new(initial.into())),
    //     }
    // }

    //     pub fn get(&self) -> String {
    //         self.routes.read().expect("lock poisoned").clone()
    //     }
    //
    //     pub fn set(&self, body: impl Into<String>) {
    //         *self.routes.write().expect("lock poisoned") = body.into();
    //     }
}

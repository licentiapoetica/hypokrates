use std::collections::HashMap;

use crate::watchers::NotificationRoute;

#[derive(Default)]
struct Maps {
    clients: HashMap<String, matrix_sdk::Client>,
    /// The writer each account's token refreshes are saved under, so a replaced client's are not.
    writers: HashMap<String, u64>,
    routes: HashMap<String, NotificationRoute>,
}

/// Outside the maps' lock: the route has a lock of its own.
fn close(route: Option<NotificationRoute>) {
    if let Some(route) = route {
        route.lock().take();
    }
}

#[derive(Default)]
pub(crate) struct AccountClients {
    inner: parking_lot::Mutex<Maps>,
}

impl AccountClients {
    pub(crate) fn get(&self, account_id: &str) -> Option<matrix_sdk::Client> {
        self.inner.lock().clients.get(account_id).cloned()
    }

    pub(crate) fn contains(&self, account_id: &str) -> bool {
        self.inner.lock().clients.contains_key(account_id)
    }

    pub(crate) fn insert(&self, account_id: &str, client: matrix_sdk::Client) {
        self.inner
            .lock()
            .clients
            .insert(account_id.to_owned(), client);
    }

    pub(crate) fn account_ids(&self) -> Vec<String> {
        self.inner.lock().clients.keys().cloned().collect()
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn clients(&self) -> Vec<matrix_sdk::Client> {
        self.inner.lock().clients.values().cloned().collect()
    }

    pub(crate) fn writer(&self, account_id: &str) -> Option<u64> {
        self.inner.lock().writers.get(account_id).copied()
    }

    pub(crate) fn set_writer(&self, account_id: &str, writer: u64) {
        self.inner
            .lock()
            .writers
            .insert(account_id.to_owned(), writer);
    }

    pub(crate) fn route(&self, account_id: &str) -> Option<NotificationRoute> {
        self.inner.lock().routes.get(account_id).cloned()
    }

    /// The route already kept for the account wins over `route`.
    pub(crate) fn keep_route(
        &self,
        account_id: &str,
        route: NotificationRoute,
    ) -> NotificationRoute {
        self.inner
            .lock()
            .routes
            .entry(account_id.to_owned())
            .or_insert(route)
            .clone()
    }

    pub(crate) fn remove(&self, account_id: &str) {
        let route = {
            let mut inner = self.inner.lock();
            inner.writers.remove(account_id);
            inner.clients.remove(account_id);
            inner.routes.remove(account_id)
        };
        close(route);
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.inner.lock().clients.len()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.inner.lock().clients.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn writers(&self) -> usize {
        self.inner.lock().writers.len()
    }
}

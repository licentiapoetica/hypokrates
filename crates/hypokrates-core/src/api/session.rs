use std::sync::Arc;
use std::sync::atomic::Ordering;

use matrix_sdk::ruma::OwnedRoomId;
use matrix_sdk::ruma::api::federation::discovery::get_server_version;
use serde::{Deserialize, Serialize};

use super::{Handler, SessionHandler};
use crate::protocol::{
    HomeserverSoftwareView, OAuthMetadataView, RpcError, ServerSupportView,
    SessionInfo, SyncStatus,
};
use crate::{Core, SignedIn};

domain! {
    restore,
    list_accounts,
    switch_account,
    remove_account,
    logout,
    reset_local_cache,
    homeserver_info,
    oauth_metadata,
    access_token,
    sync_status,
    retry_sync,
    server_features,
    server_support,
    delayed_events_supported,
    qr_grant_supported,
    set_search_options,
    set_network_conditions,
    set_app_in_foreground,
    set_read_room,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type))]
pub struct SearchTuning {
    pub crawl_pause_ms: u32,
    pub trickle_pause_ms: u32,
    pub flush_interval_secs: u32,
    pub batch: u32,
    pub base_events: u32,
    pub max_events: u32,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct RestoreParams {}

impl Handler for RestoreParams {
    type Ok = Option<SessionInfo>;

    async fn run(self, core: &Arc<Core>) -> Result<Option<SessionInfo>, RpcError> {
        core.restore().await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct ListAccountsParams {}

impl Handler for ListAccountsParams {
    type Ok = Vec<SessionInfo>;

    async fn run(self, core: &Arc<Core>) -> Result<Vec<SessionInfo>, RpcError> {
        core.list_accounts().await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct SwitchAccountParams {
    pub account_id: String,
}

impl Handler for SwitchAccountParams {
    type Ok = SessionInfo;

    async fn run(self, core: &Arc<Core>) -> Result<SessionInfo, RpcError> {
        core.switch_account(self).await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct RemoveAccountParams {
    pub account_id: String,
}

impl Handler for RemoveAccountParams {
    type Ok = ();

    async fn run(self, core: &Arc<Core>) -> Result<(), RpcError> {
        core.remove_inactive_account(self).await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct LogoutParams {}

impl Handler for LogoutParams {
    type Ok = ();

    async fn run(self, core: &Arc<Core>) -> Result<(), RpcError> {
        core.logout().await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct ResetLocalCacheParams {}

impl Handler for ResetLocalCacheParams {
    type Ok = ();

    #[cfg(not(target_family = "wasm"))]
    async fn run(self, core: &Arc<Core>) -> Result<(), RpcError> {
        core.reset_local_cache().await
    }

    #[cfg(target_family = "wasm")]
    fn run(self, _core: &Arc<Core>) -> impl Future<Output = Result<(), RpcError>> {
        std::future::ready(Err(crate::protocol::RpcCode::Unsupported.into()))
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct HomeserverInfoParams {}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct HomeserverInfoOk {
    pub homeserver: String,
    pub server: Option<HomeserverSoftwareView>,
}

impl SessionHandler for HomeserverInfoParams {
    type Ok = HomeserverInfoOk;

    async fn run(self, session: &SignedIn) -> Result<HomeserverInfoOk, RpcError> {
        let client = session.client();
        let server = match client.send(get_server_version::v1::Request::new()).await {
            Ok(response) => response.server.map(software_view),
            Err(error) => {
                tracing::debug!(%error, "the homeserver did not report its version");
                delegated_server_software(client).await
            }
        };

        Ok(HomeserverInfoOk {
            homeserver: client.homeserver().to_string(),
            server,
        })
    }
}

fn software_view(server: get_server_version::v1::Server) -> HomeserverSoftwareView {
    HomeserverSoftwareView {
        name: server.name,
        version: server.version,
    }
}

async fn delegated_server_software(client: &matrix_sdk::Client) -> Option<HomeserverSoftwareView> {
    #[derive(Deserialize)]
    struct WellKnown {
        #[serde(rename = "m.server")]
        server: String,
    }
    #[derive(Deserialize)]
    struct Version {
        server: Option<get_server_version::v1::Server>,
    }

    async fn get_json<T: serde::de::DeserializeOwned>(
        client: &matrix_sdk::Client,
        url: &str,
    ) -> Option<T> {
        let response = client
            .http_client()
            .raw()
            .get(url)
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        serde_json::from_slice(&response.bytes().await.ok()?).ok()
    }

    let server_name = client.user_id()?.server_name();
    let well_known = get_json::<WellKnown>(
        client,
        &format!("https://{server_name}/.well-known/matrix/server"),
    )
    .await;
    let host = federation_host(
        server_name.as_str(),
        well_known.as_ref().map(|known| known.server.as_str()),
    );
    let version = get_json::<Version>(
        client,
        &format!("https://{host}/_matrix/federation/v1/version"),
    )
    .await;
    version?.server.map(software_view)
}

fn federation_host(server_name: &str, delegated: Option<&str>) -> String {
    let host = delegated.unwrap_or(server_name);
    let has_port = host
        .rsplit(']')
        .next()
        .is_some_and(|tail| tail.contains(':'));
    if has_port {
        host.to_owned()
    } else {
        format!("{host}:8448")
    }
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct RequestOpenIdTokenOk {
    pub access_token: String,
    pub matrix_server_name: String,
    pub expires_in: u32,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct AccessTokenParams {}

impl Handler for AccessTokenParams {
    type Ok = Option<String>;

    fn run(self, core: &Arc<Core>) -> impl Future<Output = Result<Option<String>, RpcError>> {
        std::future::ready(
            core.signed_in()
                .map(|session| session.client().access_token()),
        )
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct SyncStatusParams {}

impl Handler for SyncStatusParams {
    type Ok = SyncStatus;

    fn run(self, core: &Arc<Core>) -> impl Future<Output = Result<SyncStatus, RpcError>> {
        std::future::ready(
            core.signed_in()
                .map(|session| core.shown_sync_status(session.sync_service().state().get())),
        )
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct RetrySyncParams {}

impl SessionHandler for RetrySyncParams {
    type Ok = ();

    async fn run(self, session: &SignedIn) -> Result<(), RpcError> {
        session
            .until_ended(session.core().retry_sync(&session.sync_service()))
            .await;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct OauthMetadataParams {}

impl SessionHandler for OauthMetadataParams {
    type Ok = Option<OAuthMetadataView>;

    async fn run(self, session: &SignedIn) -> Result<Option<OAuthMetadataView>, RpcError> {
        let client = session.client();
        Ok(session
            .core()
            .oauth_metadata(client, "oauth_metadata")
            .await?
            .as_ref()
            .map(crate::oauth_metadata::view))
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct ServerFeaturesParams {}

impl SessionHandler for ServerFeaturesParams {
    type Ok = Vec<String>;

    async fn run(self, session: &SignedIn) -> Result<Vec<String>, RpcError> {
        session.server_features().await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct ServerSupportParams {}

impl SessionHandler for ServerSupportParams {
    type Ok = ServerSupportView;

    async fn run(self, session: &SignedIn) -> Result<ServerSupportView, RpcError> {
        session.server_support().await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct DelayedEventsSupportedParams {}

impl SessionHandler for DelayedEventsSupportedParams {
    type Ok = bool;

    async fn run(self, session: &SignedIn) -> Result<bool, RpcError> {
        session.scheduling_supported().await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct QrGrantSupportedParams {}

impl SessionHandler for QrGrantSupportedParams {
    type Ok = bool;

    async fn run(self, session: &SignedIn) -> Result<bool, RpcError> {
        session.qr_grant_supported().await
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct SetSearchOptionsParams {
    pub sharing: bool,
    pub disk_budget_mb: u32,
    pub crawler: bool,
    pub server_search: bool,
    pub tuning: SearchTuning,
}

impl Handler for SetSearchOptionsParams {
    type Ok = ();

    async fn run(self, core: &Arc<Core>) -> Result<(), RpcError> {
        let session = core.signed_in().ok();
        let was_sharing = core
            .settings
            .search_sharing
            .swap(self.sharing, Ordering::Relaxed);
        if !self.sharing {
            if was_sharing && let Some(session) = &session {
                session.forget_search_sharing().await;
            }
            if let Some(session) = &session {
                session.cancel_search_peers();
                session.state().search_peers.reset();
            }
        }
        let tuning = self.tuning.clamped();
        *core.settings.search_tuning.lock() = tuning;
        if let Some(session) = &session {
            session.state().search_crawl.lock().tuning = tuning;
        }
        core.settings
            .search_crawler_enabled
            .store(self.crawler, Ordering::Relaxed);
        core.settings
            .server_search_enabled
            .store(self.server_search, Ordering::Relaxed);
        if let Some(session) = &session {
            session
                .state()
                .search_index
                .lock()
                .await
                .set_disk_budget_mb(self.disk_budget_mb);
        }
        if let Some(session) = &session {
            session.refresh_search_sharing().await;
        }

        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct SetNetworkConditionsParams {
    pub available: bool,
    pub unmetered: bool,
}

impl Handler for SetNetworkConditionsParams {
    type Ok = ();

    async fn run(self, core: &Arc<Core>) -> Result<(), RpcError> {
        core.update_network_conditions(self.available, self.unmetered)
            .await;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct SetAppInForegroundParams {
    pub foreground: bool,
}

impl Handler for SetAppInForegroundParams {
    type Ok = ();

    async fn run(self, core: &Arc<Core>) -> Result<(), RpcError> {
        core.update_app_in_foreground(self.foreground).await;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "typegen", derive(specta::Type), specta(inline))]
pub struct SetReadRoomParams {
    #[cfg_attr(feature = "typegen", specta(type = Option<String>))]
    #[serde(default)]
    pub room_id: Option<OwnedRoomId>,
}

impl Handler for SetReadRoomParams {
    type Ok = ();

    fn run(self, core: &Arc<Core>) -> impl Future<Output = Result<(), RpcError>> {
        if let Ok(session) = core.signed_in() {
            session.set_read_room(self.room_id);
        }
        std::future::ready(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use super::federation_host;

    #[test]
    fn federation_host_follows_delegation_and_defaults_to_8448() {
        assert_eq!(
            federation_host("example.org", Some("fed.example.org")),
            "fed.example.org:8448"
        );
        assert_eq!(
            federation_host("example.org", Some("fed.example.org:443")),
            "fed.example.org:443"
        );
        assert_eq!(federation_host("example.org", None), "example.org:8448");
        assert_eq!(federation_host("[::1]", None), "[::1]:8448");
        assert_eq!(federation_host("[::1]:8008", None), "[::1]:8008");
    }
}


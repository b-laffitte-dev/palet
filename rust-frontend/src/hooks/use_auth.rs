//! État d'authentification global (context Dioxus), persisté en localStorage.

use crate::services::api::{self, ApiService};
use crate::utils::nav::{guard_action, GuardAction};
use crate::Route;
use dioxus::prelude::*;
use palet_shared::{LoginRequest, RegisterRequest, UserProfile, UserRole};
use uuid::Uuid;

#[derive(Clone, PartialEq, Default)]
pub struct AuthState {
    pub user: Option<UserProfile>,
    pub error: Option<String>,
}

impl AuthState {
    pub fn load() -> Self {
        Self {
            user: api::stored_user(),
            error: None,
        }
    }

    pub fn is_authenticated(&self) -> bool {
        api::stored_access_token().is_some() && self.user.is_some()
    }
}

/// Fournit le signal global d'auth (appelé une fois dans App).
///
/// Ne pas appeler de hook (`use_signal`) dans la closure de
/// `use_context_provider` : en Dioxus 0.7, `use_hook` garde la liste des
/// hooks empruntée pendant l'initialiseur → BorrowMutError au premier
/// rendu (page noire).
pub fn provide_auth() {
    let auth = use_signal(AuthState::load);
    use_context_provider(|| auth);
}

/// Accès au signal global d'auth depuis n'importe quel composant.
pub fn use_auth() -> Signal<AuthState> {
    use_context::<Signal<AuthState>>()
}

/// Garde de route : applique [`guard_action`] à la route courante.
///
/// Doit être appelé dans un composant descendant du `Router` (ex. `Layout`,
/// `Home`). Redirige via le navigateur quand la route n'est pas autorisée et
/// renvoie `true` si la route courante est accessible (permet de masquer le
/// contenu protégé le temps de la redirection).
/// (rôle, club rattaché) de la session courante ; `(None, None)` si anonyme.
fn session_creds(auth: &AuthState) -> (Option<UserRole>, Option<Uuid>) {
    if auth.is_authenticated() {
        match &auth.user {
            Some(u) => (Some(u.role), u.club_id),
            None => (None, None),
        }
    } else {
        (None, None)
    }
}

pub fn use_auth_guard() -> bool {
    let route = use_route::<Route>();
    let auth = use_auth();
    let navigator = use_navigator();
    let (role, club_id) = session_creds(&auth.read());
    let allowed = matches!(guard_action(&route, role, club_id), GuardAction::Allow);
    use_effect(move || {
        // `router().current()` relit le signal interne de la route et
        // `auth.read()` l'état d'auth : l'effet se réexécute à chaque
        // changement de route, de connexion, de rôle ou de club.
        let (role, club_id) = session_creds(&auth.read());
        if let GuardAction::Redirect(target) =
            guard_action(&router().current::<Route>(), role, club_id)
        {
            navigator.push(target);
        }
    });
    allowed
}

pub async fn login(email: &str, password: &str) -> Result<(), String> {
    let mut auth = use_auth();
    let response = ApiService::new()
        .login(&LoginRequest {
            email: email.to_string(),
            password: password.to_string(),
        })
        .await?;
    api::save_session(&response.token, &response.user);
    auth.set(AuthState {
        user: Some(response.user),
        error: None,
    });
    Ok(())
}

pub async fn register(request: RegisterRequest) -> Result<(), String> {
    let mut auth = use_auth();
    let response = ApiService::new().register(&request).await?;
    api::save_session(&response.token, &response.user);
    auth.set(AuthState {
        user: Some(response.user),
        error: None,
    });
    Ok(())
}

pub async fn logout() {
    let mut auth = use_auth();
    if let Some(refresh) = api::stored_refresh_token() {
        let _ = ApiService::new().logout(&refresh).await;
    }
    api::clear_session();
    auth.set(AuthState::default());
}

/// Resynchronise le profil stocké via `GET /auth/me` (le rôle est relu en
/// base côté backend, issue #34) : corrige un rôle/club_id modifié après le
/// login (promotion par un admin) sans attendre une reconnexion — le lien
/// « Administration » apparaît dès le chargement suivant. Appelé au démarrage
/// de l'app ; sans token stocké, ne fait rien.
pub async fn refresh_current_user() {
    if api::stored_access_token().is_none() {
        return;
    }
    let Ok(user) = ApiService::new().me().await else {
        return;
    };
    api::save_user(&user);
    let mut auth = use_auth();
    auth.set(AuthState {
        user: Some(user),
        error: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[component]
    fn AuthProbe() -> Element {
        let auth = use_auth();
        let connecte = auth.read().is_authenticated();
        rsx! { div { id: "auth-probe", "connecté:{connecte}" } }
    }

    #[component]
    fn TestApp() -> Element {
        provide_auth();
        rsx! { AuthProbe {} }
    }

    /// Le provider d'auth doit rendre sans panic et fournir le contexte
    /// aux composants enfants (régression : hook dans l'initialiseur de
    /// `use_context_provider` → BorrowMutError → page noire).
    #[test]
    fn provide_auth_fournit_le_contexte_sans_panic() {
        let mut dom = VirtualDom::new(TestApp);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("auth-probe"), "rendu vide: {html}");
        assert!(html.contains("connecté:false"), "rendu inattendu: {html}");
    }

    #[component]
    fn RefreshProbe() -> Element {
        use_future(|| async move { refresh_current_user().await });
        rsx! { div { id: "refresh-probe" } }
    }

    /// Sans token stocké (hors WASM : pas de localStorage), la resync du
    /// profil au démarrage doit être un no-op sans panic.
    #[test]
    fn refresh_current_user_sans_token_est_un_noop() {
        #[component]
        fn AppWithRefresh() -> Element {
            provide_auth();
            rsx! { RefreshProbe {} }
        }
        let mut dom = VirtualDom::new(AppWithRefresh);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("refresh-probe"), "rendu vide: {html}");
        assert!(api::stored_access_token().is_none());
    }
}

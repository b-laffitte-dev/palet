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

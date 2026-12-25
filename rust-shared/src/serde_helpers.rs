//! Helpers de (dé)sérialisation serde partagés par les DTO du crate.
//!
//! Ré-exportés à la racine dans `lib.rs` pour préserver les chemins
//! d'attribut `crate::serde_option_rfc3339`, `crate::double_option` et
//! `de_option_option`.

/// (Dé)sérialise un `Option<OffsetDateTime>` en chaîne RFC 3339, comme le
/// faisait `chrono::DateTime<Utc>`.
pub mod serde_option_rfc3339 {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use time::OffsetDateTime;

    #[derive(Serialize, Deserialize)]
    struct Wrapper(#[serde(with = "time::serde::rfc3339")] pub OffsetDateTime);

    pub fn serialize<S: Serializer>(
        value: &Option<OffsetDateTime>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.as_ref().map(|v| Wrapper(*v)).serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<OffsetDateTime>, D::Error> {
        Ok(Option::<Wrapper>::deserialize(deserializer)?.map(|w| w.0))
    }
}

/// (Dé)sérialise un `Option<Option<T>>` en trois états JSON distincts :
/// champ absent = `None` (inchangé), `null` = `Some(None)` (effacer),
/// valeur = `Some(Some(v))`. Utilisé par les `Update*Request` pour distinguer
/// « non renseigné » de « remis à NULL ».
///
/// C'est l'unique implémentation de cette logique dans le crate :
/// [`de_option_option`](crate::de_option_option) est un wrapper mince qui
/// lui délègue.
pub mod double_option {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S, T>(value: &Option<Option<T>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        T: Serialize,
    {
        match value {
            Some(Some(v)) => v.serialize(serializer),
            _ => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de>,
    {
        struct Visitor<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Visitor<T> {
            type Value = Option<Option<T>>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("null ou une valeur")
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(Some(None))
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(Some(None))
            }
            fn visit_some<D2>(self, d: D2) -> Result<Self::Value, D2::Error>
            where
                D2: Deserializer<'de>,
            {
                T::deserialize(d).map(|v| Some(Some(v)))
            }
        }
        deserializer.deserialize_option(Visitor(std::marker::PhantomData))
    }
}

/// Désérialise un `Option<Option<T>>` en distinguant le champ **absent**
/// (`None`, via `#[serde(default)]`) du **`null` explicite** (`Some(None)`) :
/// pour les DTO d'update partiel, `null` signifie « effacer la valeur ».
///
/// Wrapper mince conservé pour préserver le chemin d'attribut
/// `deserialize_with = "de_option_option"` : l'implémentation unique est
/// [`double_option::deserialize`], à laquelle cette fonction délègue.
pub fn de_option_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    double_option::deserialize(deserializer)
}

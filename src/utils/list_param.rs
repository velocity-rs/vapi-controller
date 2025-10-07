//! Utility for generating Kubernetes ListParams with custom label selectors.
//!
//! This module provides a function to construct a [`ListParams`] object with
//! label selectors based on a key prefix and a map of key-value pairs.
//!
//! # Example
//!
//! ```rust
//! use std::collections::HashMap;
//! use vapi_controller::utils::list_param_generator;
//!
//! let mut map = HashMap::new();
//! map.insert("env", "prod".to_string());
//! let params = list_param_generator("app-", map);
//! assert_eq!(params.labels(), Some("app-env=prod".to_string()));
//! ```

use kube::api::ListParams;
use std::fmt::Display;
use std::hash::Hash;

/// Generates a [`ListParams`] with label selectors from a key prefix and key-value map.
///
/// # Arguments
/// * `key_prefix` - Prefix to prepend to each key in the label selector.
/// * `map` - An iterator of key-value pairs to be converted into label selectors.
///
/// # Returns
/// A [`ListParams`] object with the constructed label selector string.
///
/// # Example
/// ```
/// let params = list_param_generator("prefix-", vec![("foo", "bar".to_string())]);
/// assert_eq!(params.labels(), Some("prefix-foo=bar".to_string()));
/// ```
pub fn list_param_generator<K>(
    key_prefix: &str,
    map: impl IntoIterator<Item = (K, String)>,
) -> ListParams
where
    K: Eq + Hash + AsRef<str> + Display,
{
    let mut labels = String::new();
    for (key, value) in map {
        if !labels.is_empty() {
            labels.push(',');
        }
        labels.push_str(&format!("{}{}={}", key_prefix, key, value));
    }
    ListParams::default().labels(&labels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kube::api::ListParams;
    use std::collections::HashMap;

    #[test]
    fn test_single_label() {
        let mut map = HashMap::new();
        map.insert("foo", "bar".to_string());
        let params = list_param_generator("prefix-", map);
        assert_eq!(params, ListParams::default().labels("prefix-foo=bar"));
    }
}

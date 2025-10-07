use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use validator::{Validate};


static PATH_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z0-9]{2,12}$").unwrap());
static VER_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(new|patch|minor|major)$").unwrap());

#[derive(Deserialize, Serialize, Debug, Validate)]
pub struct ObjectDefinition {
    #[validate(regex(path = PATH_REGEX, 
        message = "Org must be lowercase letters/numbers, 2-12 characters", 
        code = "REQ_VAL_ERR"))]
    pub org: String,
    #[validate(regex(path = PATH_REGEX, 
        message = "App must be lowercase letters/numbers, 2-12 characters", 
        code = "REQ_VAL_ERR"))]
    pub app: String,
    #[validate(regex(path = PATH_REGEX, 
        message = "Namespace must be lowercase letters/numbers, 2-12 characters", 
        code = "REQ_VAL_ERR"))]
    pub namespace: String,
    #[validate(regex(path = PATH_REGEX, 
        message = "Name must be lowercase letters/numbers, 2-12 characters", 
        code = "REQ_VAL_ERR"))]
    pub name: String,
    #[validate(regex(path = VER_REGEX, 
        message = "Version must be one of: new, patch, minor, major", 
        code = "REQ_VAL_ERR"))]
    pub version: String,
    pub schema: Value,
    // exits
    //
}
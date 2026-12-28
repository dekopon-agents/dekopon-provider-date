use dekopon_date_provider::DateProvider;
use dekopon_provider_sdk_testkit::conformance;
use std::path::PathBuf;

pub(super) type TestResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub(super) fn component() -> TestResult<PathBuf> {
    let path = std::env::var_os("DEKOPON_PROVIDER_COMPONENT")
        .ok_or("DEKOPON_PROVIDER_COMPONENT must point at built component")?;
    let path = PathBuf::from(path);
    conformance::<DateProvider>(&path)?;
    Ok(path)
}

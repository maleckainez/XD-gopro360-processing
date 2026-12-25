use super::*;

#[test]
fn smb_config_should_store_provided_values() {
    let conf = SmbConfig::new(
        "SERWER".to_string(),
        "SMB".to_string(),
        "admin".to_string(),
        "test_passwd".to_string(),
        "Volumes/smb/nagrania".to_string(),
    );
    assert_eq!(conf.host, "SERWER");
    assert_eq!(conf.share, "SMB");
    assert_eq!(conf.user, "admin");
    assert_eq!(conf.password, "test_passwd");
    assert_eq!(conf.target, "Volumes/smb/nagrania");
}

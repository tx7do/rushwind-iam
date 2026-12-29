//! Shared enum ↔ string mappings between the proto enums (i32 wire form)
//! and the varchar storage columns — the reference's proto enums carry
//! `as_str_name` spellings that the golden DDL stores verbatim.

use proto::proto::identity::service::v1::user;

/// sys_users.gender ↔ user::Gender.
pub fn gender_to_str(v: i32) -> &'static str {
    user::Gender::try_from(v)
        .map(|g| g.as_str_name())
        .unwrap_or("SECRET")
}

pub fn gender_from_str(s: &str) -> i32 {
    match s {
        "MALE" => user::Gender::Male as i32,
        "FEMALE" => user::Gender::Female as i32,
        _ => user::Gender::Secret as i32,
    }
}

/// sys_users.status ↔ user::Status.
pub fn user_status_to_str(v: i32) -> &'static str {
    user::Status::try_from(v)
        .map(|s| s.as_str_name())
        .unwrap_or("NORMAL")
}

pub fn user_status_from_str(s: &str) -> i32 {
    match s {
        "DISABLED" => user::Status::Disabled as i32,
        "PENDING" => user::Status::Pending as i32,
        "LOCKED" => user::Status::Locked as i32,
        "EXPIRED" => user::Status::Expired as i32,
        "CLOSED" => user::Status::Closed as i32,
        _ => user::Status::Normal as i32,
    }
}

/// The generic status spellings (roles / permissions / tenants /
/// applications … ride ON/OFF-family varchar columns in the reference;
/// the proto sides declare their own enums — services that map a
/// varchar column onto a proto enum spell the mapping at the call site).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gender_round_trips_the_reference_spellings() {
        assert_eq!(gender_to_str(user::Gender::Male as i32), "MALE");
        assert_eq!(gender_to_str(user::Gender::Secret as i32), "SECRET");
        assert_eq!(gender_from_str("MALE"), user::Gender::Male as i32);
        assert_eq!(gender_from_str("secret"), user::Gender::Secret as i32);
        assert_eq!(gender_from_str(""), user::Gender::Secret as i32);
    }

    #[test]
    fn user_status_round_trips_the_reference_spellings() {
        assert_eq!(user_status_to_str(user::Status::Normal as i32), "NORMAL");
        assert_eq!(user_status_to_str(user::Status::Closed as i32), "CLOSED");
        assert_eq!(user_status_from_str("LOCKED"), user::Status::Locked as i32);
        assert_eq!(
            user_status_from_str("whatever"),
            user::Status::Normal as i32
        );
    }
}

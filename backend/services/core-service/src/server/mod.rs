//! The server layer — the gRPC face assembly (the tonic registry),
//! mirroring the reference's `internal/server`. The service modules
//! live in [`crate::service`]; this module owns registration only, and
//! the OIDC protocol REST face mounts on the sibling `protocol` module
//! (Phase 2).

pub mod protocol;

use std::sync::Arc;

use crate::service::{
    api_service::ApiService,
    authentication_service::AuthenticationService,
    dict_entry_service::DictEntryService,
    dict_type_service::DictTypeService,
    language_service::LanguageService,
    menu_service::MenuService,
    org_unit_service::{
        OrgUnitService as OrgUnitServiceImpl, PositionService as PositionServiceImpl,
    },
    permission_service::{PermissionGroupService, PermissionService as PermissionServiceImpl},
    role_service::RoleService as RoleServiceImpl,
    tenant_service::TenantService as TenantServiceImpl,
    user_service::UserService as UserServiceImpl,
};
use crate::state::AppState;

use proto::proto::application::service::v1::application_service_server::ApplicationServiceServer;
use proto::proto::audit::service::v1::{
    api_audit_log_service_server::ApiAuditLogServiceServer,
    data_access_audit_log_service_server::DataAccessAuditLogServiceServer,
    login_audit_log_service_server::LoginAuditLogServiceServer,
    operation_audit_log_service_server::OperationAuditLogServiceServer,
    permission_audit_log_service_server::PermissionAuditLogServiceServer,
};
use proto::proto::authentication::service::v1::authentication_service_server::AuthenticationServiceServer;
use proto::proto::authentication::service::v1::user_credential_service_server::UserCredentialServiceServer;
use proto::proto::authentication::service::v1::{
    api_token_service_server::ApiTokenServiceServer,
    login_policy_service_server::LoginPolicyServiceServer, mfa_service_server::MfaServiceServer,
};
use proto::proto::dict::service::v1::{
    dict_entry_service_server::DictEntryServiceServer,
    dict_type_service_server::DictTypeServiceServer,
    language_service_server::LanguageServiceServer,
};
use proto::proto::identity::service::v1::{
    directory_sync_service_server::DirectorySyncServiceServer,
    federation_service_server::FederationServiceServer,
    tenant_config_service_server::TenantConfigServiceServer,
};
use proto::proto::identity::service::v1::{
    org_unit_service_server::OrgUnitServiceServer, position_service_server::PositionServiceServer,
    scim_service_server::ScimServiceServer, tenant_service_server::TenantServiceServer,
    user_profile_service_server::UserProfileServiceServer, user_service_server::UserServiceServer,
};
use proto::proto::internal_message::service::v1::{
    internal_message_category_service_server::InternalMessageCategoryServiceServer,
    internal_message_recipient_service_server::InternalMessageRecipientServiceServer,
    internal_message_service_server::InternalMessageServiceServer,
};
use proto::proto::monitor::service::v1::{
    consent_service_server::ConsentServiceServer,
    monitor_alert_rule_service_server::MonitorAlertRuleServiceServer,
    recycle_bin_service_server::RecycleBinServiceServer,
};
use proto::proto::notification::service::v1::{
    notification_preference_service_server::NotificationPreferenceServiceServer,
    notification_rule_service_server::NotificationRuleServiceServer,
    notification_service_server::NotificationServiceServer,
    notification_template_service_server::NotificationTemplateServiceServer,
};
use proto::proto::notification_channel::service::v1::notification_channel_service_server::NotificationChannelServiceServer;
use proto::proto::permission::service::v1::policy_evaluation_log_service_server::PolicyEvaluationLogServiceServer;
use proto::proto::permission::service::v1::{
    dynamic_group_service_server::DynamicGroupServiceServer,
    permission_group_service_server::PermissionGroupServiceServer,
    permission_policy_service_server::PermissionPolicyServiceServer,
    permission_service_server::PermissionServiceServer,
    privilege_elevation_service_server::PrivilegeElevationServiceServer,
    relation_tuple_service_server::RelationTupleServiceServer,
    role_service_server::RoleServiceServer,
};
use proto::proto::resource::service::v1::{
    api_service_server::ApiServiceServer, menu_service_server::MenuServiceServer,
};
use proto::proto::task::service::v1::task_service_server::TaskServiceServer;

/// The domain gRPC registry. A service absent from the served list (or
/// a method left to its generated default) answers Unimplemented — the
/// reference's servers register every module the same way and land
/// their logic module by module.
pub fn registry(state: Arc<AppState>) -> tonic::service::Routes {
    let auth = AuthenticationService {
        state: Arc::clone(&state),
    };
    let identity = UserServiceImpl {
        state: Arc::clone(&state),
    };
    let tenant = TenantServiceImpl {
        state: Arc::clone(&state),
    };
    let org = OrgUnitServiceImpl {
        state: Arc::clone(&state),
    };
    let position = PositionServiceImpl {
        state: Arc::clone(&state),
    };
    let role = RoleServiceImpl {
        state: Arc::clone(&state),
    };
    let permission = PermissionServiceImpl {
        state: Arc::clone(&state),
    };
    let permission_group = PermissionGroupService {
        state: Arc::clone(&state),
    };
    let permission_policy = crate::service::permission_domain_services::PermissionPolicyService {
        state: Arc::clone(&state),
    };
    let relation_tuple = crate::service::permission_domain_services::RelationTupleService {
        state: Arc::clone(&state),
    };
    let privilege_elevation =
        crate::service::permission_domain_services::PrivilegeElevationService {
            state: Arc::clone(&state),
        };
    let dynamic_group = crate::service::permission_domain_services::DynamicGroupService {
        state: Arc::clone(&state),
    };
    let consent = crate::service::consent_service::ConsentService {
        state: Arc::clone(&state),
    };
    let scim = crate::service::scim_service::ScimService {
        state: Arc::clone(&state),
    };
    let credential = crate::service::user_credential_service::UserCredentialService {
        state: Arc::clone(&state),
    };
    let user_profile = crate::service::user_profile_service::UserProfileService {
        state: Arc::clone(&state),
    };
    let menu = MenuService {
        state: Arc::clone(&state),
    };
    let api = ApiService {
        state: Arc::clone(&state),
    };
    let dict_type = DictTypeService {
        state: Arc::clone(&state),
    };
    let dict_entry = DictEntryService {
        state: Arc::clone(&state),
    };
    let language = LanguageService {
        state: Arc::clone(&state),
    };

    tonic::service::Routes::default()
        .add_service(AuthenticationServiceServer::new(auth))
        .add_service(ApplicationServiceServer::new(
            crate::service::application_service::ApplicationService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(ApiAuditLogServiceServer::new(
            crate::service::audit_log_services::ApiAuditLogService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(LoginAuditLogServiceServer::new(
            crate::service::audit_log_services::LoginAuditLogService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(OperationAuditLogServiceServer::new(
            crate::service::audit_log_services::OperationAuditLogService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(DataAccessAuditLogServiceServer::new(
            crate::service::audit_log_services2::DataAccessAuditLogService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(PermissionAuditLogServiceServer::new(
            crate::service::audit_log_services2::PermissionAuditLogService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(PolicyEvaluationLogServiceServer::new(
            crate::service::audit_log_services2::PolicyEvaluationLogService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(MfaServiceServer::new(
            crate::service::mfa_service::MfaService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(RecycleBinServiceServer::new(
            crate::service::recycle_bin_service::RecycleBinService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(ApiTokenServiceServer::new(
            crate::service::ops_services::ApiTokenService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(LoginPolicyServiceServer::new(
            crate::service::ops_services::LoginPolicyService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(TaskServiceServer::new(
            crate::service::ops_services::TaskService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(InternalMessageServiceServer::new(
            crate::service::msg_services::InternalMessageService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(InternalMessageCategoryServiceServer::new(
            crate::service::msg_services::InternalMessageCategoryService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(InternalMessageRecipientServiceServer::new(
            crate::service::msg_services::InternalMessageRecipientService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(MonitorAlertRuleServiceServer::new(
            crate::service::msg_services::MonitorAlertRuleService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(NotificationChannelServiceServer::new(
            crate::service::notification_services::NotificationChannelService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(NotificationRuleServiceServer::new(
            crate::service::notification_services::NotificationRuleService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(NotificationTemplateServiceServer::new(
            crate::service::notification_services::NotificationTemplateService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(NotificationPreferenceServiceServer::new(
            crate::service::notification_services::NotificationPreferenceService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(NotificationServiceServer::new(
            crate::service::notification_services::NotificationService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(DirectorySyncServiceServer::new(
            crate::service::directory_sync_service::DirectorySyncService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(FederationServiceServer::new(
            crate::service::federation_services::FederationService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(TenantConfigServiceServer::new(
            crate::service::federation_services::TenantConfigService {
                state: Arc::clone(&state),
            },
        ))
        .add_service(UserServiceServer::new(identity))
        .add_service(TenantServiceServer::new(tenant))
        .add_service(OrgUnitServiceServer::new(org))
        .add_service(PositionServiceServer::new(position))
        .add_service(RoleServiceServer::new(role))
        .add_service(PermissionServiceServer::new(permission))
        .add_service(PermissionGroupServiceServer::new(permission_group))
        .add_service(PermissionPolicyServiceServer::new(permission_policy))
        .add_service(RelationTupleServiceServer::new(relation_tuple))
        .add_service(PrivilegeElevationServiceServer::new(privilege_elevation))
        .add_service(DynamicGroupServiceServer::new(dynamic_group))
        .add_service(ConsentServiceServer::new(consent))
        .add_service(ScimServiceServer::new(scim))
        .add_service(UserCredentialServiceServer::new(credential))
        .add_service(UserProfileServiceServer::new(user_profile))
        .add_service(MenuServiceServer::new(menu))
        .add_service(ApiServiceServer::new(api))
        .add_service(DictTypeServiceServer::new(dict_type))
        .add_service(DictEntryServiceServer::new(dict_entry))
        .add_service(LanguageServiceServer::new(language))
}

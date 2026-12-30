// emitted 44 proxy impls
//! Generated thin-BFF proxies — a table of `passthrough_proxy!`
//! invocations, one per BFF face (see services/proxy_kit.rs for the
//! pass/drop/stub/hand method kinds; the BFF and domain methods share
//! their message types by contract, so no mapping rides here).
//! DO NOT EDIT; regenerate via scripts/gen-proxies.py when the
//! contract re-syncs. Hand-written faces (authentication — captcha/
//! cookie concerns; admin-portal aggregation; file-transfer multipart)
//! live in their own modules.
#![allow(clippy::all)]
#![allow(missing_docs)]

use crate::passthrough_proxy;
use proto::proto::application::service::v1 as application_v1;
use proto::proto::audit::service::v1 as audit_v1;
use proto::proto::authentication::service::v1 as authentication_v1;
use proto::proto::dict::service::v1 as dict_v1;
use proto::proto::identity::service::v1 as identity_v1;
use proto::proto::internal_message::service::v1 as internal_message_v1;
use proto::proto::notification::service::v1 as notification_v1;
use proto::proto::notification_channel::service::v1 as notification_channel_v1;
use proto::proto::pagination;
use proto::proto::permission::service::v1 as permission_v1;
use proto::proto::resource::service::v1 as resource_v1;
use proto::proto::task::service::v1 as task_v1;

passthrough_proxy! {
    /// The pass-through proxy of `ApiAuditLogServiceHandlers`.
    proto::gen_admin::services::ApiAuditLogServiceHandlers for ApiAuditLogProxy {
        client: audit_v1::api_audit_log_service_client::ApiAuditLogServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> audit_v1::ListApiAuditLogResponse,
            pass get(audit_v1::GetApiAuditLogRequest) -> audit_v1::ApiAuditLog,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `ApiServiceHandlers`.
    proto::gen_admin::services::ApiServiceHandlers for ApiProxy {
        client: resource_v1::api_service_client::ApiServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> resource_v1::ListApiResponse,
            pass get(resource_v1::GetApiRequest) -> resource_v1::Api,
            pass create(resource_v1::CreateApiRequest) -> pbjson_types::Empty,
            pass update(resource_v1::UpdateApiRequest) -> pbjson_types::Empty,
            pass delete(resource_v1::DeleteApiRequest) -> pbjson_types::Empty,
            hand sync_apis(pbjson_types::Empty) -> pbjson_types::Empty => sync_apis,
            hand get_walk_route_data(pbjson_types::Empty)
                -> resource_v1::ListApiResponse => walk_route_data,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `ApiTokenServiceHandlers`.
    proto::gen_admin::services::ApiTokenServiceHandlers for ApiTokenProxy {
        client: authentication_v1::api_token_service_client::ApiTokenServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass create(authentication_v1::CreateApiTokenRequest)
                -> authentication_v1::CreateApiTokenResponse,
            pass list(authentication_v1::ListApiTokensRequest)
                -> authentication_v1::ListApiTokensResponse,
            pass delete(authentication_v1::DeleteApiTokenRequest) -> pbjson_types::Empty,
            pass update_status(authentication_v1::UpdateApiTokenStatusRequest)
                -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `ApplicationServiceHandlers`.
    proto::gen_admin::services::ApplicationServiceHandlers for ApplicationProxy {
        client: application_v1::application_service_client::ApplicationServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> application_v1::ListApplicationResponse,
            pass get(application_v1::GetApplicationRequest) -> application_v1::Application,
            pass create(application_v1::CreateApplicationRequest)
                -> application_v1::CreateApplicationResponse,
            pass update(application_v1::UpdateApplicationRequest) -> pbjson_types::Empty,
            pass delete(application_v1::DeleteApplicationRequest) -> pbjson_types::Empty,
            pass reset_client_secret(application_v1::ResetClientSecretRequest)
                -> application_v1::ResetClientSecretResponse,
            pass debug_oidc_flow(application_v1::DebugOidcFlowRequest)
                -> application_v1::DebugOidcFlowResponse,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `DataAccessAuditLogServiceHandlers`.
    proto::gen_admin::services::DataAccessAuditLogServiceHandlers for DataAccessAuditLogProxy {
        client: audit_v1::data_access_audit_log_service_client::DataAccessAuditLogServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> audit_v1::ListDataAccessAuditLogResponse,
            pass get(audit_v1::GetDataAccessAuditLogRequest) -> audit_v1::DataAccessAuditLog,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `DictEntryServiceHandlers`.
    proto::gen_admin::services::DictEntryServiceHandlers for DictEntryProxy {
        client: dict_v1::dict_entry_service_client::DictEntryServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> dict_v1::ListDictEntryResponse,
            pass create(dict_v1::CreateDictEntryRequest) -> pbjson_types::Empty,
            pass update(dict_v1::UpdateDictEntryRequest) -> pbjson_types::Empty,
            pass delete(dict_v1::DeleteDictEntryRequest) -> pbjson_types::Empty,
            pass list_by_type_code(dict_v1::ListDictEntryByTypeCodeRequest)
                -> dict_v1::ListDictEntryByTypeCodeResponse,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `DictTypeServiceHandlers`.
    proto::gen_admin::services::DictTypeServiceHandlers for DictTypeProxy {
        client: dict_v1::dict_type_service_client::DictTypeServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> dict_v1::ListDictTypeResponse,
            pass get(dict_v1::GetDictTypeRequest) -> dict_v1::DictType,
            pass create(dict_v1::CreateDictTypeRequest) -> pbjson_types::Empty,
            pass update(dict_v1::UpdateDictTypeRequest) -> pbjson_types::Empty,
            pass delete(dict_v1::DeleteDictTypeRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `DirectorySyncServiceHandlers`.
    proto::gen_admin::services::DirectorySyncServiceHandlers for DirectorySyncProxy {
        client: identity_v1::directory_sync_service_client::DirectorySyncServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            hand list_directory_connectors(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListDirectoryConnectorsResponse => dir_list_connectors,
            hand sync_directory(proto::proto::admin::service::v1::SyncDirectoryRequest)
                -> proto::proto::admin::service::v1::SyncDirectoryResponse => dir_sync,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `DynamicGroupServiceHandlers`.
    proto::gen_admin::services::DynamicGroupServiceHandlers for DynamicGroupProxy {
        client: permission_v1::dynamic_group_service_client::DynamicGroupServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListDynamicGroupResponse,
            pass get(permission_v1::GetDynamicGroupRequest) -> permission_v1::DynamicGroup,
            pass create(permission_v1::CreateDynamicGroupRequest) -> pbjson_types::Empty,
            pass update(permission_v1::UpdateDynamicGroupRequest) -> pbjson_types::Empty,
            pass delete(permission_v1::DeleteDynamicGroupRequest) -> pbjson_types::Empty,
            pass reconcile(permission_v1::ReconcileDynamicGroupRequest)
                -> permission_v1::ReconcileDynamicGroupResponse,
            pass reconcile_all(permission_v1::ReconcileAllDynamicGroupsRequest)
                -> permission_v1::ReconcileAllDynamicGroupsResponse,
            pass preview(permission_v1::PreviewDynamicGroupRequest)
                -> permission_v1::PreviewDynamicGroupResponse,
            pass list_groups_for_user(permission_v1::ListDynamicGroupsForUserRequest)
                -> permission_v1::ListDynamicGroupsForUserResponse,
            pass reconcile_user(permission_v1::ReconcileDynamicGroupUserRequest)
                -> permission_v1::ReconcileDynamicGroupUserResponse,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `FederationServiceHandlers`.
    proto::gen_admin::services::FederationServiceHandlers for FederationProxy {
        client: identity_v1::federation_service_client::FederationServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            hand list_enabled_providers(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListProvidersResponse => fed_list_enabled_providers,
            hand authorize(proto::proto::admin::service::v1::AuthorizeFederationRequest)
                -> proto::proto::admin::service::v1::AuthorizeFederationResponse => fed_authorize,
            hand callback(proto::proto::admin::service::v1::FederationCallbackRequest)
                -> proto::proto::admin::service::v1::FederationCallbackResponse => fed_callback,
            hand callback_get(proto::proto::admin::service::v1::FederationCallbackRequest)
                -> proto::proto::admin::service::v1::FederationCallbackResponse => fed_callback,
            hand list_providers(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListProvidersResponse => fed_list_providers,
            hand create_provider(proto::proto::admin::service::v1::CreateProviderRequest)
                -> proto::proto::admin::service::v1::IdentityProvider => fed_create_provider,
            hand update_provider(proto::proto::admin::service::v1::UpdateProviderRequest)
                -> proto::proto::admin::service::v1::IdentityProvider => fed_update_provider,
            hand delete_provider(proto::proto::admin::service::v1::DeleteProviderRequest)
                -> pbjson_types::Empty => fed_delete_provider,
            hand list_provider_identities(
                proto::proto::admin::service::v1::ListProviderIdentitiesRequest
            ) -> proto::proto::admin::service::v1::ListUserIdentitiesResponse => fed_list_provider_identities,
            hand list_my_identities(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListUserIdentitiesResponse => fed_list_my_identities,
            hand unlink_my_identity(proto::proto::admin::service::v1::UnlinkIdentityRequest)
                -> pbjson_types::Empty => fed_unlink_my_identity,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `InternalMessageCategoryServiceHandlers`.
    proto::gen_admin::services::InternalMessageCategoryServiceHandlers
        for InternalMessageCategoryProxy {
        client: internal_message_v1::internal_message_category_service_client::
            InternalMessageCategoryServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest)
                -> internal_message_v1::ListInternalMessageCategoryResponse,
            pass get(internal_message_v1::GetInternalMessageCategoryRequest)
                -> internal_message_v1::InternalMessageCategory,
            pass create(internal_message_v1::CreateInternalMessageCategoryRequest)
                -> pbjson_types::Empty,
            pass update(internal_message_v1::UpdateInternalMessageCategoryRequest)
                -> pbjson_types::Empty,
            pass delete(internal_message_v1::DeleteInternalMessageCategoryRequest)
                -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `InternalMessageRecipientServiceHandlers`.
    proto::gen_admin::services::InternalMessageRecipientServiceHandlers
        for InternalMessageRecipientProxy {
        client: internal_message_v1::internal_message_recipient_service_client::
            InternalMessageRecipientServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list_user_inbox(pagination::PagingRequest)
                -> internal_message_v1::ListUserInboxResponse,
            pass delete_notification_from_inbox(
                internal_message_v1::DeleteNotificationFromInboxRequest
            ) -> pbjson_types::Empty,
            pass mark_notification_as_read(internal_message_v1::MarkNotificationAsReadRequest)
                -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `InternalMessageServiceHandlers`.
    proto::gen_admin::services::InternalMessageServiceHandlers for InternalMessageProxy {
        client: internal_message_v1::internal_message_service_client::InternalMessageServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list_message(pagination::PagingRequest)
                -> internal_message_v1::ListInternalMessageResponse,
            pass get_message(internal_message_v1::GetInternalMessageRequest)
                -> internal_message_v1::InternalMessage,
            pass update_message(internal_message_v1::UpdateInternalMessageRequest)
                -> pbjson_types::Empty,
            pass delete_message(internal_message_v1::DeleteInternalMessageRequest)
                -> pbjson_types::Empty,
            pass send_message(internal_message_v1::SendMessageRequest)
                -> internal_message_v1::SendMessageResponse,
            pass revoke_message(internal_message_v1::RevokeMessageRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `LanguageServiceHandlers`.
    proto::gen_admin::services::LanguageServiceHandlers for LanguageProxy {
        client: dict_v1::language_service_client::LanguageServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> dict_v1::ListLanguageResponse,
            pass get(dict_v1::GetLanguageRequest) -> dict_v1::Language,
            pass create(dict_v1::CreateLanguageRequest) -> pbjson_types::Empty,
            pass update(dict_v1::UpdateLanguageRequest) -> pbjson_types::Empty,
            pass delete(dict_v1::DeleteLanguageRequest) -> pbjson_types::Empty,
            pass batch_create(dict_v1::BatchCreateLanguagesRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `LoginAuditLogServiceHandlers`.
    proto::gen_admin::services::LoginAuditLogServiceHandlers for LoginAuditLogProxy {
        client: audit_v1::login_audit_log_service_client::LoginAuditLogServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> audit_v1::ListLoginAuditLogResponse,
            pass get(audit_v1::GetLoginAuditLogRequest) -> audit_v1::LoginAuditLog,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `LoginPolicyServiceHandlers`.
    proto::gen_admin::services::LoginPolicyServiceHandlers for LoginPolicyProxy {
        client: authentication_v1::login_policy_service_client::LoginPolicyServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> authentication_v1::ListLoginPolicyResponse,
            pass get(authentication_v1::GetLoginPolicyRequest) -> authentication_v1::LoginPolicy,
            pass create(authentication_v1::CreateLoginPolicyRequest) -> pbjson_types::Empty,
            pass update(authentication_v1::UpdateLoginPolicyRequest) -> pbjson_types::Empty,
            pass delete(authentication_v1::DeleteLoginPolicyRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `MenuServiceHandlers`.
    proto::gen_admin::services::MenuServiceHandlers for MenuProxy {
        client: resource_v1::menu_service_client::MenuServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> resource_v1::ListMenuResponse,
            pass get(resource_v1::GetMenuRequest) -> resource_v1::Menu,
            pass create(resource_v1::CreateMenuRequest) -> pbjson_types::Empty,
            pass update(resource_v1::UpdateMenuRequest) -> pbjson_types::Empty,
            pass delete(resource_v1::DeleteMenuRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `MfaServiceHandlers`.
    proto::gen_admin::services::MfaServiceHandlers for MfaProxy {
        client: authentication_v1::mfa_service_client::MfaServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            renamed get_m_f_a_status(authentication_v1::GetMfaStatusRequest)
                -> authentication_v1::GetMfaStatusResponse => get_mfa_status,
            pass list_enrolled_methods(authentication_v1::ListEnrolledMethodsRequest)
                -> authentication_v1::ListEnrolledMethodsResponse,
            pass start_enroll_method(authentication_v1::StartEnrollMethodRequest)
                -> authentication_v1::StartEnrollMethodResponse,
            pass confirm_enroll_method(authentication_v1::ConfirmEnrollMethodRequest)
                -> authentication_v1::ConfirmEnrollMethodResponse,
            renamed disable_m_f_a(authentication_v1::DisableMfaRequest)
                -> pbjson_types::Empty => disable_mfa,
            renamed revoke_m_f_a_device(authentication_v1::RevokeMfaDeviceRequest)
                -> pbjson_types::Empty => revoke_mfa_device,
            pass generate_backup_codes(authentication_v1::GenerateBackupCodesRequest)
                -> authentication_v1::GenerateBackupCodesResponse,
            pass list_backup_codes(authentication_v1::ListBackupCodesRequest)
                -> authentication_v1::ListBackupCodesResponse,
            renamed start_m_f_a_challenge(authentication_v1::StartMfaChallengeRequest)
                -> authentication_v1::StartMfaChallengeResponse => start_mfa_challenge,
            renamed verify_m_f_a_challenge(authentication_v1::VerifyMfaChallengeRequest)
                -> authentication_v1::VerifyMfaChallengeResponse => verify_mfa_challenge,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `MonitorAlertRuleServiceHandlers`.
    proto::gen_admin::services::MonitorAlertRuleServiceHandlers for MonitorAlertRuleProxy {
        client: monitor_v1::monitor_alert_rule_service_client::MonitorAlertRuleServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            hand list(pagination::PagingRequest)
                -> proto::proto::admin::service::v1::ListMonitorAlertRulesResponse => alert_list,
            hand create(proto::proto::admin::service::v1::CreateMonitorAlertRuleRequest)
                -> proto::proto::admin::service::v1::MonitorAlertRule => alert_create,
            hand update(proto::proto::admin::service::v1::UpdateMonitorAlertRuleRequest)
                -> pbjson_types::Empty => alert_update,
            hand delete(proto::proto::admin::service::v1::DeleteMonitorAlertRuleRequest)
                -> pbjson_types::Empty => alert_delete,
            hand status(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::EvaluateMonitorMetricsResponse => alert_status,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `NotificationChannelServiceHandlers`.
    proto::gen_admin::services::NotificationChannelServiceHandlers for NotificationChannelProxy {
        client: notification_channel_v1::notification_channel_service_client::
            NotificationChannelServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            renamed list_notification_channel(pagination::PagingRequest)
                -> notification_channel_v1::ListNotificationChannelResponse => list,
            renamed get_notification_channel(notification_channel_v1::GetNotificationChannelRequest)
                -> notification_channel_v1::NotificationChannel => get,
            renamed create_notification_channel(
                notification_channel_v1::CreateNotificationChannelRequest
            ) -> notification_channel_v1::NotificationChannel => create,
            renamed update_notification_channel(
                notification_channel_v1::UpdateNotificationChannelRequest
            ) -> pbjson_types::Empty => update,
            renamed delete_notification_channel(
                notification_channel_v1::DeleteNotificationChannelRequest
            ) -> pbjson_types::Empty => delete,
            renamed send_test_email(notification_channel_v1::SendTestEmailRequest)
                -> pbjson_types::Empty => send_test_email,
            renamed send_test(notification_channel_v1::SendTestRequest)
                -> pbjson_types::Empty => send_test,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `NotificationPreferenceServiceHandlers`.
    proto::gen_admin::services::NotificationPreferenceServiceHandlers
        for NotificationPreferenceProxy {
        client: notification_v1::notification_preference_service_client::
            NotificationPreferenceServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            renamed get_my_notification_preference(pbjson_types::Empty)
                -> notification_v1::NotificationPreference => get_my_notification_preference,
            renamed update_my_notification_preference(
                notification_v1::UpdateNotificationPreferenceRequest
            ) -> notification_v1::NotificationPreference => update_my_notification_preference,
            renamed list_my_notification_categories(pbjson_types::Empty)
                -> notification_v1::ListMyNotificationCategoriesResponse => list_my_notification_categories,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `NotificationRuleServiceHandlers`.
    proto::gen_admin::services::NotificationRuleServiceHandlers for NotificationRuleProxy {
        client: notification_v1::notification_rule_service_client::NotificationRuleServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            renamed list_notification_rule(pagination::PagingRequest)
                -> notification_v1::ListNotificationRuleResponse => list,
            renamed get_notification_rule(notification_v1::GetNotificationRuleRequest)
                -> notification_v1::NotificationRule => get,
            renamed create_notification_rule(notification_v1::CreateNotificationRuleRequest)
                -> notification_v1::NotificationRule => create,
            renamed update_notification_rule(notification_v1::UpdateNotificationRuleRequest)
                -> pbjson_types::Empty => update,
            renamed delete_notification_rule(notification_v1::DeleteNotificationRuleRequest)
                -> pbjson_types::Empty => delete,
            renamed test_dispatch_notification(notification_v1::TestDispatchNotificationRequest)
                -> notification_v1::TestDispatchNotificationResponse => test_dispatch,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `NotificationServiceHandlers`.
    proto::gen_admin::services::NotificationServiceHandlers for NotificationProxy {
        client: notification_v1::notification_service_client::NotificationServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            renamed list_notification_delivery(pagination::PagingRequest)
                -> notification_v1::ListNotificationDeliveryResponse => list_delivery,
            renamed get_notification_delivery(notification_v1::GetNotificationDeliveryRequest)
                -> notification_v1::NotificationDelivery => get_delivery,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `NotificationTemplateServiceHandlers`.
    proto::gen_admin::services::NotificationTemplateServiceHandlers for NotificationTemplateProxy {
        client: notification_v1::notification_template_service_client::
            NotificationTemplateServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            renamed list_notification_template(pagination::PagingRequest)
                -> notification_v1::ListNotificationTemplateResponse => list_notification_template,
            renamed get_notification_template(notification_v1::GetNotificationTemplateRequest)
                -> notification_v1::NotificationTemplate => get_notification_template,
            renamed create_notification_template(notification_v1::CreateNotificationTemplateRequest)
                -> notification_v1::NotificationTemplate => create_notification_template,
            renamed update_notification_template(notification_v1::UpdateNotificationTemplateRequest)
                -> pbjson_types::Empty => update_notification_template,
            renamed delete_notification_template(notification_v1::DeleteNotificationTemplateRequest)
                -> pbjson_types::Empty => delete_notification_template,
            renamed render_notification_template(notification_v1::RenderNotificationTemplateRequest)
                -> notification_v1::RenderNotificationTemplateResponse => render_notification_template,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `OperationAuditLogServiceHandlers`.
    proto::gen_admin::services::OperationAuditLogServiceHandlers for OperationAuditLogProxy {
        client: audit_v1::operation_audit_log_service_client::OperationAuditLogServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> audit_v1::ListOperationAuditLogResponse,
            pass get(audit_v1::GetOperationAuditLogRequest) -> audit_v1::OperationAuditLog,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `OrgUnitServiceHandlers`.
    proto::gen_admin::services::OrgUnitServiceHandlers for OrgUnitProxy {
        client: identity_v1::org_unit_service_client::OrgUnitServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> identity_v1::ListOrgUnitResponse,
            pass get(identity_v1::GetOrgUnitRequest) -> identity_v1::OrgUnit,
            pass create(identity_v1::CreateOrgUnitRequest) -> pbjson_types::Empty,
            pass update(identity_v1::UpdateOrgUnitRequest) -> pbjson_types::Empty,
            pass delete(identity_v1::DeleteOrgUnitRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `PermissionAuditLogServiceHandlers`.
    proto::gen_admin::services::PermissionAuditLogServiceHandlers for PermissionAuditLogProxy {
        client: audit_v1::permission_audit_log_service_client::PermissionAuditLogServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> audit_v1::ListPermissionAuditLogResponse,
            pass get(audit_v1::GetPermissionAuditLogRequest) -> audit_v1::PermissionAuditLog,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `PermissionGroupServiceHandlers`.
    proto::gen_admin::services::PermissionGroupServiceHandlers for PermissionGroupProxy {
        client: permission_v1::permission_group_service_client::PermissionGroupServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListPermissionGroupResponse,
            pass get(permission_v1::GetPermissionGroupRequest) -> permission_v1::PermissionGroup,
            pass create(permission_v1::CreatePermissionGroupRequest) -> pbjson_types::Empty,
            pass update(permission_v1::UpdatePermissionGroupRequest) -> pbjson_types::Empty,
            pass delete(permission_v1::DeletePermissionGroupRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `PermissionPolicyServiceHandlers`.
    proto::gen_admin::services::PermissionPolicyServiceHandlers for PermissionPolicyProxy {
        client: permission_v1::permission_policy_service_client::PermissionPolicyServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListPermissionPolicyResponse,
            pass get(permission_v1::GetPermissionPolicyRequest) -> permission_v1::PermissionPolicy,
            pass create(permission_v1::CreatePermissionPolicyRequest) -> pbjson_types::Empty,
            pass update(permission_v1::UpdatePermissionPolicyRequest) -> pbjson_types::Empty,
            pass delete(permission_v1::DeletePermissionPolicyRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `PermissionServiceHandlers`.
    proto::gen_admin::services::PermissionServiceHandlers for PermissionProxy {
        client: permission_v1::permission_service_client::PermissionServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListPermissionResponse,
            pass get(permission_v1::GetPermissionRequest) -> permission_v1::Permission,
            pass create(permission_v1::CreatePermissionRequest) -> pbjson_types::Empty,
            pass update(permission_v1::UpdatePermissionRequest) -> pbjson_types::Empty,
            pass delete(permission_v1::DeletePermissionRequest) -> pbjson_types::Empty,
            stub sync_permissions(pbjson_types::Empty) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `PolicyEvaluationLogServiceHandlers`.
    proto::gen_admin::services::PolicyEvaluationLogServiceHandlers for PolicyEvaluationLogProxy {
        client: permission_v1::policy_evaluation_log_service_client::
            PolicyEvaluationLogServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListPolicyEvaluationLogResponse,
            pass get(permission_v1::GetPolicyEvaluationLogRequest)
                -> permission_v1::PolicyEvaluationLog,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `PositionServiceHandlers`.
    proto::gen_admin::services::PositionServiceHandlers for PositionProxy {
        client: identity_v1::position_service_client::PositionServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> identity_v1::ListPositionResponse,
            pass get(identity_v1::GetPositionRequest) -> identity_v1::Position,
            pass create(identity_v1::CreatePositionRequest) -> pbjson_types::Empty,
            pass update(identity_v1::UpdatePositionRequest) -> pbjson_types::Empty,
            pass delete(identity_v1::DeletePositionRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `PrivilegeElevationServiceHandlers`.
    proto::gen_admin::services::PrivilegeElevationServiceHandlers for PrivilegeElevationProxy {
        client: permission_v1::privilege_elevation_service_client::PrivilegeElevationServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListPrivilegeElevationResponse,
            pass get(permission_v1::GetPrivilegeElevationRequest)
                -> permission_v1::PrivilegeElevation,
            pass create(permission_v1::CreatePrivilegeElevationRequest)
                -> permission_v1::PrivilegeElevation,
            pass approve(permission_v1::ApprovePrivilegeElevationRequest) -> pbjson_types::Empty,
            pass revoke(permission_v1::RevokePrivilegeElevationRequest) -> pbjson_types::Empty,
            pass list_active_for_user(permission_v1::ListActivePrivilegeElevationsRequest)
                -> permission_v1::ListPrivilegeElevationResponse,
            pass expire(permission_v1::ExpirePrivilegeElevationsRequest)
                -> permission_v1::ExpirePrivilegeElevationsResponse,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `RecycleBinServiceHandlers`.
    proto::gen_admin::services::RecycleBinServiceHandlers for RecycleBinProxy {
        client: monitor_v1::recycle_bin_service_client::RecycleBinServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            hand list(proto::proto::admin::service::v1::ListRecycleBinRequest)
                -> proto::proto::admin::service::v1::ListRecycleBinResponse => recycle_list,
            hand restore(proto::proto::admin::service::v1::RestoreRecycleBinItemRequest)
                -> pbjson_types::Empty => recycle_restore,
            hand purge(proto::proto::admin::service::v1::PurgeRecycleBinItemRequest)
                -> pbjson_types::Empty => recycle_purge,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `RelationTupleServiceHandlers`.
    proto::gen_admin::services::RelationTupleServiceHandlers for RelationTupleProxy {
        client: permission_v1::relation_tuple_service_client::RelationTupleServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListRelationTupleResponse,
            pass get(permission_v1::GetRelationTupleRequest) -> permission_v1::RelationTuple,
            pass create(permission_v1::CreateRelationTupleRequest) -> pbjson_types::Empty,
            pass update(permission_v1::UpdateRelationTupleRequest) -> pbjson_types::Empty,
            pass delete(permission_v1::DeleteRelationTupleRequest) -> pbjson_types::Empty,
            pass check(permission_v1::CheckRelationTupleRequest)
                -> permission_v1::CheckRelationTupleResponse,
            pass bulk_write(permission_v1::BulkWriteRelationTuplesRequest)
                -> permission_v1::BulkWriteRelationTuplesResponse,
            pass export(pbjson_types::Empty) -> permission_v1::ExportRelationTuplesResponse,
            pass list_users_for_object(permission_v1::ListUsersForObjectRequest)
                -> permission_v1::ListUsersForObjectResponse,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `RiskEventServiceHandlers`.
    proto::gen_admin::services::RiskEventServiceHandlers for RiskEventProxy {
        client: authentication_v1::authentication_service_client::AuthenticationServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            renamed list(pagination::PagingRequest)
                -> authentication_v1::ListRiskEventsResponse => list_risk_events,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `RoleServiceHandlers`.
    proto::gen_admin::services::RoleServiceHandlers for RoleProxy {
        client: permission_v1::role_service_client::RoleServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> permission_v1::ListRoleResponse,
            pass get(permission_v1::GetRoleRequest) -> permission_v1::Role,
            pass create(permission_v1::CreateRoleRequest) -> pbjson_types::Empty,
            pass update(permission_v1::UpdateRoleRequest) -> pbjson_types::Empty,
            pass delete(permission_v1::DeleteRoleRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `ScimTokenServiceHandlers`.
    proto::gen_admin::services::ScimTokenServiceHandlers for ScimTokenProxy {
        client: identity_v1::scim_service_client::ScimServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            hand create_scim_token(proto::proto::admin::service::v1::CreateScimTokenRequest)
                -> proto::proto::admin::service::v1::CreateScimTokenResponse => scim_create_token,
            hand list_scim_tokens(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListScimTokensResponse => scim_list_tokens,
            hand delete_scim_token(proto::proto::admin::service::v1::DeleteScimTokenRequest)
                -> pbjson_types::Empty => scim_delete_token,
            hand create_provision_target(
                proto::proto::admin::service::v1::CreateProvisionTargetRequest
            ) -> proto::proto::admin::service::v1::ProvisionTarget => scim_create_target,
            hand list_provision_targets(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListProvisionTargetsResponse => scim_list_targets,
            hand delete_provision_target(
                proto::proto::admin::service::v1::DeleteProvisionTargetRequest
            ) -> pbjson_types::Empty => scim_delete_target,
            hand set_provision_target_enabled(
                proto::proto::admin::service::v1::SetProvisionTargetEnabledRequest
            ) -> pbjson_types::Empty => scim_set_target_enabled,
            hand push_user_to_targets(proto::proto::admin::service::v1::PushUserToTargetsRequest)
                -> proto::proto::admin::service::v1::PushProvisionResponse => scim_push_user,
            hand push_group_to_targets(proto::proto::admin::service::v1::PushGroupToTargetsRequest)
                -> proto::proto::admin::service::v1::PushProvisionResponse => scim_push_group,
            hand push_all_to_target(proto::proto::admin::service::v1::PushAllToTargetRequest)
                -> proto::proto::admin::service::v1::PushProvisionResponse => scim_push_all,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `SessionServiceHandlers`.
    proto::gen_admin::services::SessionServiceHandlers for SessionProxy {
        client: admin_v1::session_service_client::SessionServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            hand list_my_sessions(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListSessionsResponse => list_my_sessions,
            hand revoke_my_session(proto::proto::admin::service::v1::RevokeSessionRequest)
                -> pbjson_types::Empty => revoke_my_session,
            hand revoke_other_sessions(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::RevokeSessionsResponse => revoke_other_sessions,
            hand list_all_sessions(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListSessionsResponse => list_all_sessions,
            hand revoke_any_session(proto::proto::admin::service::v1::RevokeAnySessionRequest)
                -> pbjson_types::Empty => revoke_any_session,
            hand list_user_sessions(proto::proto::admin::service::v1::ListUserSessionsRequest)
                -> proto::proto::admin::service::v1::ListSessionsResponse => list_user_sessions,
            hand revoke_user_sessions(proto::proto::admin::service::v1::RevokeUserSessionsRequest)
                -> proto::proto::admin::service::v1::RevokeSessionsResponse => revoke_user_sessions,
            hand list_my_trusted_devices(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListTrustedDevicesResponse => list_my_trusted_devices,
            hand revoke_my_trusted_device(
                proto::proto::admin::service::v1::RevokeMyTrustedDeviceRequest
            ) -> pbjson_types::Empty => revoke_my_trusted_device,
            hand revoke_all_my_trusted_devices(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::RevokeTrustedDevicesResponse => revoke_all_my_trusted_devices,
            hand list_user_trusted_devices(
                proto::proto::admin::service::v1::ListUserTrustedDevicesRequest
            ) -> proto::proto::admin::service::v1::ListTrustedDevicesResponse => list_user_trusted_devices,
            hand revoke_user_trusted_devices(
                proto::proto::admin::service::v1::RevokeUserTrustedDevicesRequest
            ) -> proto::proto::admin::service::v1::RevokeTrustedDevicesResponse => revoke_user_trusted_devices,
            hand list_my_consents(pbjson_types::Empty)
                -> proto::proto::admin::service::v1::ListConsentsResponse => list_my_consents,
            hand revoke_my_consent(proto::proto::admin::service::v1::RevokeConsentRequest)
                -> pbjson_types::Empty => revoke_my_consent,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `TaskServiceHandlers`.
    proto::gen_admin::services::TaskServiceHandlers for TaskProxy {
        client: task_v1::task_service_client::TaskServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> task_v1::ListTaskResponse,
            pass get(task_v1::GetTaskRequest) -> task_v1::Task,
            pass create(task_v1::CreateTaskRequest) -> pbjson_types::Empty,
            pass update(task_v1::UpdateTaskRequest) -> pbjson_types::Empty,
            pass delete(task_v1::DeleteTaskRequest) -> pbjson_types::Empty,
            pass list_task_type_name(pbjson_types::Empty) -> task_v1::ListTaskTypeNameResponse,
            pass restart_all_task(pbjson_types::Empty) -> task_v1::RestartAllTaskResponse,
            pass start_all_task(pbjson_types::Empty) -> pbjson_types::Empty,
            pass stop_all_task(pbjson_types::Empty) -> pbjson_types::Empty,
            pass control_task(task_v1::ControlTaskRequest) -> pbjson_types::Empty,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `TenantConfigServiceHandlers`.
    proto::gen_admin::services::TenantConfigServiceHandlers for TenantConfigProxy {
        client: identity_v1::tenant_config_service_client::TenantConfigServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass export_tenant_config(identity_v1::ExportTenantConfigRequest)
                -> identity_v1::TenantConfigExport,
            pass import_tenant_config(identity_v1::ImportTenantConfigRequest)
                -> identity_v1::ImportTenantConfigResponse,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `TenantServiceHandlers`.
    proto::gen_admin::services::TenantServiceHandlers for TenantProxy {
        client: identity_v1::tenant_service_client::TenantServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> identity_v1::ListTenantResponse,
            pass get(identity_v1::GetTenantRequest) -> identity_v1::Tenant,
            drop create(identity_v1::CreateTenantRequest) -> pbjson_types::Empty,
            pass update(identity_v1::UpdateTenantRequest) -> pbjson_types::Empty,
            pass delete(identity_v1::DeleteTenantRequest) -> pbjson_types::Empty,
            pass create_tenant_with_admin_user(identity_v1::CreateTenantWithAdminUserRequest)
                -> pbjson_types::Empty,
            pass tenant_exists(identity_v1::TenantExistsRequest)
                -> identity_v1::TenantExistsResponse,
            hand get_branding(proto::proto::admin::service::v1::GetBrandingRequest)
                -> proto::proto::admin::service::v1::BrandingResponse => tenant_branding,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `UserProfileServiceHandlers`.
    proto::gen_admin::services::UserProfileServiceHandlers for UserProfileProxy {
        client: identity_v1::user_profile_service_client::UserProfileServiceClient<
            tonic::transport::Channel,
        >,
        behaviors: behaviors,
        methods: [
            pass get_user(pbjson_types::Empty) -> identity_v1::User,
            pass update_user(identity_v1::UpdateUserRequest) -> pbjson_types::Empty,
            hand change_password(identity_v1::ChangePasswordRequest)
                -> pbjson_types::Empty => profile_change_password,
            hand upload_avatar(identity_v1::UploadAvatarRequest)
                -> identity_v1::UploadAvatarResponse => profile_seam,
            hand delete_avatar(pbjson_types::Empty) -> pbjson_types::Empty => profile_seam,
            hand bind_contact(identity_v1::BindContactRequest)
                -> pbjson_types::Empty => profile_seam,
            hand verify_contact(identity_v1::VerifyContactRequest)
                -> pbjson_types::Empty => profile_seam,
            hand close_account(identity_v1::CloseAccountRequest)
                -> pbjson_types::Empty => profile_close_account,
            hand list_my_authorized_apps(pbjson_types::Empty)
                -> proto::proto::monitor::service::v1::ListMyAuthorizedAppsResponse => profile_list_my_authorized_apps,
            hand revoke_my_authorized_app(
                proto::proto::monitor::service::v1::RevokeMyAuthorizedAppRequest
            ) -> pbjson_types::Empty => profile_revoke_my_authorized_app,
        ]
    }
}

passthrough_proxy! {
    /// The pass-through proxy of `UserServiceHandlers`.
    proto::gen_admin::services::UserServiceHandlers for UserProxy {
        client: identity_v1::user_service_client::UserServiceClient<tonic::transport::Channel>,
        behaviors: behaviors,
        methods: [
            pass list(pagination::PagingRequest) -> identity_v1::ListUserResponse,
            pass get(identity_v1::GetUserRequest) -> identity_v1::User,
            pass create(identity_v1::CreateUserRequest) -> identity_v1::User,
            pass update(identity_v1::UpdateUserRequest) -> pbjson_types::Empty,
            pass delete(identity_v1::DeleteUserRequest) -> pbjson_types::Empty,
            pass user_exists(identity_v1::UserExistsRequest) -> identity_v1::UserExistsResponse,
            pass batch_create(identity_v1::BatchCreateUsersRequest)
                -> identity_v1::BatchCreateUsersResponse,
            hand edit_user_password(identity_v1::EditUserPasswordRequest)
                -> pbjson_types::Empty => edit_user_password,
        ]
    }
}


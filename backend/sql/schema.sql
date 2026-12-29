-- Golden DDL（从 pg_catalog 导出；空库引导时按语句原样执行）

-- Name: iam_applications; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "iam_applications" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "remark" character varying,
  "tenant_id" bigint DEFAULT 0 NOT NULL,
  "name" character varying NOT NULL,
  "client_id" character varying NOT NULL,
  "client_secret_hash" character varying,
  "redirect_uris" jsonb NOT NULL,
  "grant_types" jsonb NOT NULL,
  "scopes" jsonb NOT NULL,
  "backchannel_logout_uri" character varying DEFAULT ''::character varying NOT NULL,
  "frontchannel_logout_uri" character varying DEFAULT ''::character varying NOT NULL,
  "logo_url" character varying,
  "description" character varying,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "custom_claims_json" text,
  "saml_config_json" text,
  "registration_token_hash" text
);
-- Name: TABLE iam_applications; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE iam_applications IS '接入应用（OIDC client 注册表）';
-- Name: COLUMN iam_applications.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.id IS 'id';
-- Name: COLUMN iam_applications.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.created_at IS '创建时间';
-- Name: COLUMN iam_applications.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.updated_at IS '更新时间';
-- Name: COLUMN iam_applications.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.deleted_at IS '删除时间';
-- Name: COLUMN iam_applications.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.created_by IS '创建者ID';
-- Name: COLUMN iam_applications.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.updated_by IS '更新者ID';
-- Name: COLUMN iam_applications.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.deleted_by IS '删除者ID';
-- Name: COLUMN iam_applications.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.remark IS '备注';
-- Name: COLUMN iam_applications.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.tenant_id IS '归属租户ID';
-- Name: COLUMN iam_applications.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.name IS '应用名称';
-- Name: COLUMN iam_applications.client_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.client_id IS '客户端ID（OIDC client_id，签发后不可改）';
-- Name: COLUMN iam_applications.client_secret_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.client_secret_hash IS '客户端密钥哈希（sha256-constant-time 比对，不存明文）';
-- Name: COLUMN iam_applications.redirect_uris; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.redirect_uris IS '授权回调地址白名单（精确匹配）';
-- Name: COLUMN iam_applications.grant_types; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.grant_types IS '授权类型白名单（authorization_code / refresh_token）';
-- Name: COLUMN iam_applications.scopes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.scopes IS '可申请的 scope 白名单（openid/profile/email）';
-- Name: COLUMN iam_applications.backchannel_logout_uri; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.backchannel_logout_uri IS 'Back-Channel Logout 通知地址（OIDC Back-Channel Logout 1.0；空=不通知）';
-- Name: COLUMN iam_applications.frontchannel_logout_uri; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.frontchannel_logout_uri IS 'Front-Channel Logout 地址（OIDC Front-Channel Logout 1.0；会话登出时经浏览器 iframe 通知；空=不通知）';
-- Name: COLUMN iam_applications.logo_url; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.logo_url IS '应用Logo地址';
-- Name: COLUMN iam_applications.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.description IS '应用描述';
-- Name: COLUMN iam_applications.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.status IS '状态（ON/OFF；string 与 DTO 直通，非管理枚举域）';
-- Name: COLUMN iam_applications.custom_claims_json; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.custom_claims_json IS '自定义 claims 注入(JSON object 文本;键值对并入该应用的 id_token/access_token,协议保留键不覆盖)';
-- Name: COLUMN iam_applications.saml_config_json; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.saml_config_json IS 'SAML SP 配置(JSON object 文本;spEntityId/acsUrl/nameIdFormat;本系统作为 SAML IdP 对该 SP 签发断言)';
-- Name: COLUMN iam_applications.registration_token_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_applications.registration_token_hash IS '动态客户端注册(RFC 7591/7592)的 registration_access_token sha256 hash;空=非动态注册';
-- Name: iam_applications_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "iam_applications" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.iam_applications_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: iam_authorization_codes; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "iam_authorization_codes" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "code" character varying NOT NULL,
  "client_id" character varying NOT NULL,
  "user_id" bigint NOT NULL,
  "redirect_uri" character varying NOT NULL,
  "scope" character varying DEFAULT 'openid'::character varying NOT NULL,
  "code_challenge" character varying,
  "code_challenge_method" character varying,
  "nonce" character varying,
  "expires_at" timestamp with time zone NOT NULL,
  "used" boolean DEFAULT false NOT NULL
);
-- Name: TABLE iam_authorization_codes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE iam_authorization_codes IS 'OAuth2 授权码（一次性，短生命周期，消费后置 used）';
-- Name: COLUMN iam_authorization_codes.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.id IS 'id';
-- Name: COLUMN iam_authorization_codes.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.created_at IS '创建时间';
-- Name: COLUMN iam_authorization_codes.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.updated_at IS '更新时间';
-- Name: COLUMN iam_authorization_codes.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.deleted_at IS '删除时间';
-- Name: COLUMN iam_authorization_codes.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.code IS '授权码（签发后不可改，随机高熵）';
-- Name: COLUMN iam_authorization_codes.client_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.client_id IS '客户端ID';
-- Name: COLUMN iam_authorization_codes.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.user_id IS '授权用户ID';
-- Name: COLUMN iam_authorization_codes.redirect_uri; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.redirect_uri IS '授权请求的回调地址（token 请求必须原样回传）';
-- Name: COLUMN iam_authorization_codes.scope; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.scope IS '授权的 scope（空格分隔）';
-- Name: COLUMN iam_authorization_codes.code_challenge; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.code_challenge IS 'PKCE code_challenge';
-- Name: COLUMN iam_authorization_codes.code_challenge_method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.code_challenge_method IS 'PKCE 变换方法（S256/plain）';
-- Name: COLUMN iam_authorization_codes.nonce; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.nonce IS 'OIDC nonce（透传进 id_token 抵御重放）';
-- Name: COLUMN iam_authorization_codes.expires_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.expires_at IS '过期时间（签发 +10 分钟）';
-- Name: COLUMN iam_authorization_codes.used; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN iam_authorization_codes.used IS '是否已消费（一次性语义，重复消费触发吊销）';
-- Name: iam_authorization_codes_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "iam_authorization_codes" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.iam_authorization_codes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: internal_message_categories; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "internal_message_categories" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "is_enabled" boolean DEFAULT true,
  "sort_order" bigint DEFAULT 0,
  "remark" character varying,
  "tenant_id" bigint DEFAULT 0,
  "name" character varying,
  "code" character varying,
  "icon_url" character varying
);
-- Name: TABLE internal_message_categories; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE internal_message_categories IS '站内信消息分类表';
-- Name: COLUMN internal_message_categories.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.id IS 'id';
-- Name: COLUMN internal_message_categories.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.created_at IS '创建时间';
-- Name: COLUMN internal_message_categories.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.updated_at IS '更新时间';
-- Name: COLUMN internal_message_categories.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.deleted_at IS '删除时间';
-- Name: COLUMN internal_message_categories.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.created_by IS '创建者ID';
-- Name: COLUMN internal_message_categories.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.updated_by IS '更新者ID';
-- Name: COLUMN internal_message_categories.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.deleted_by IS '删除者ID';
-- Name: COLUMN internal_message_categories.is_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.is_enabled IS '是否启用';
-- Name: COLUMN internal_message_categories.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN internal_message_categories.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.remark IS '备注';
-- Name: COLUMN internal_message_categories.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.tenant_id IS '租户ID';
-- Name: COLUMN internal_message_categories.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.name IS '名称';
-- Name: COLUMN internal_message_categories.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.code IS '编码';
-- Name: COLUMN internal_message_categories.icon_url; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_categories.icon_url IS '图标URL';
-- Name: internal_message_categories_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "internal_message_categories" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.internal_message_categories_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: internal_message_recipients; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "internal_message_recipients" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "message_id" bigint,
  "recipient_user_id" bigint,
  "status" character varying,
  "received_at" timestamp with time zone,
  "read_at" timestamp with time zone
);
-- Name: TABLE internal_message_recipients; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE internal_message_recipients IS '站内信消息用户接收信息表';
-- Name: COLUMN internal_message_recipients.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.id IS 'id';
-- Name: COLUMN internal_message_recipients.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.created_at IS '创建时间';
-- Name: COLUMN internal_message_recipients.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.updated_at IS '更新时间';
-- Name: COLUMN internal_message_recipients.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.deleted_at IS '删除时间';
-- Name: COLUMN internal_message_recipients.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.tenant_id IS '租户ID';
-- Name: COLUMN internal_message_recipients.message_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.message_id IS '站内信内容ID';
-- Name: COLUMN internal_message_recipients.recipient_user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.recipient_user_id IS '接收者用户ID';
-- Name: COLUMN internal_message_recipients.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.status IS '消息状态';
-- Name: COLUMN internal_message_recipients.received_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.received_at IS '消息到达用户收件箱的时间';
-- Name: COLUMN internal_message_recipients.read_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_message_recipients.read_at IS '用户阅读消息的时间';
-- Name: internal_message_recipients_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "internal_message_recipients" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.internal_message_recipients_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: internal_messages; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "internal_messages" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint DEFAULT 0,
  "title" character varying,
  "content" character varying,
  "sender_id" bigint NOT NULL,
  "category_id" bigint,
  "status" character varying DEFAULT 'DRAFT'::character varying,
  "type" character varying DEFAULT 'NOTIFICATION'::character varying
);
-- Name: TABLE internal_messages; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE internal_messages IS '站内信消息表';
-- Name: COLUMN internal_messages.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.id IS 'id';
-- Name: COLUMN internal_messages.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.created_at IS '创建时间';
-- Name: COLUMN internal_messages.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.updated_at IS '更新时间';
-- Name: COLUMN internal_messages.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.deleted_at IS '删除时间';
-- Name: COLUMN internal_messages.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.created_by IS '创建者ID';
-- Name: COLUMN internal_messages.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.updated_by IS '更新者ID';
-- Name: COLUMN internal_messages.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.deleted_by IS '删除者ID';
-- Name: COLUMN internal_messages.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.tenant_id IS '租户ID';
-- Name: COLUMN internal_messages.title; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.title IS '消息标题';
-- Name: COLUMN internal_messages.content; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.content IS '消息内容';
-- Name: COLUMN internal_messages.sender_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.sender_id IS '发送者用户ID';
-- Name: COLUMN internal_messages.category_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.category_id IS '分类ID';
-- Name: COLUMN internal_messages.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.status IS '消息状态';
-- Name: COLUMN internal_messages.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN internal_messages.type IS '消息类型';
-- Name: internal_messages_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "internal_messages" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.internal_messages_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: notification_preferences; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "notification_preferences" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "user_id" bigint NOT NULL,
  "quiet_enabled" boolean DEFAULT false NOT NULL,
  "quiet_start_minute" integer DEFAULT 1320 NOT NULL,
  "quiet_end_minute" integer DEFAULT 480 NOT NULL,
  "muted_category_ids" jsonb
);
-- Name: TABLE notification_preferences; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE notification_preferences IS '用户通知偏好表（静音时段 + 分类退订）';
-- Name: COLUMN notification_preferences.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.id IS 'id';
-- Name: COLUMN notification_preferences.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.created_at IS '创建时间';
-- Name: COLUMN notification_preferences.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.updated_at IS '更新时间';
-- Name: COLUMN notification_preferences.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.deleted_at IS '删除时间';
-- Name: COLUMN notification_preferences.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.created_by IS '创建者ID';
-- Name: COLUMN notification_preferences.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.updated_by IS '更新者ID';
-- Name: COLUMN notification_preferences.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.deleted_by IS '删除者ID';
-- Name: COLUMN notification_preferences.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.user_id IS '用户ID（唯一，每用户一行）';
-- Name: COLUMN notification_preferences.quiet_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.quiet_enabled IS '是否启用实时推送静音时段（只抑制 SSE 实时推送，收件行照常落库）';
-- Name: COLUMN notification_preferences.quiet_start_minute; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.quiet_start_minute IS '静音开始：自当日 00:00 起的分钟数（0-1439）';
-- Name: COLUMN notification_preferences.quiet_end_minute; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.quiet_end_minute IS '静音结束：自当日 00:00 起的分钟数（0-1439）；跨零点窗口 start > end 合法';
-- Name: COLUMN notification_preferences.muted_category_ids; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_preferences.muted_category_ids IS '退订的站内信分类ID列表（仅约束全员广播，点对点定向发送不受影响）';
-- Name: notification_preferences_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "notification_preferences" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.notification_preferences_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: notification_templates; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "notification_templates" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "is_enabled" boolean DEFAULT true,
  "remark" character varying,
  "name" character varying,
  "code" character varying,
  "title_template" character varying,
  "content_template" character varying
);
-- Name: TABLE notification_templates; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE notification_templates IS '通知模板表';
-- Name: COLUMN notification_templates.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.id IS 'id';
-- Name: COLUMN notification_templates.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.created_at IS '创建时间';
-- Name: COLUMN notification_templates.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.updated_at IS '更新时间';
-- Name: COLUMN notification_templates.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.deleted_at IS '删除时间';
-- Name: COLUMN notification_templates.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.created_by IS '创建者ID';
-- Name: COLUMN notification_templates.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.updated_by IS '更新者ID';
-- Name: COLUMN notification_templates.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.deleted_by IS '删除者ID';
-- Name: COLUMN notification_templates.is_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.is_enabled IS '是否启用';
-- Name: COLUMN notification_templates.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.remark IS '备注';
-- Name: COLUMN notification_templates.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.name IS '模板名称';
-- Name: COLUMN notification_templates.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.code IS '模板编码（全局唯一，发送方以 template_code 引用）';
-- Name: COLUMN notification_templates.title_template; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.title_template IS '标题模板，支持 {{var}} 占位符';
-- Name: COLUMN notification_templates.content_template; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN notification_templates.content_template IS '正文模板，支持 {{var}} 占位符';
-- Name: notification_templates_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "notification_templates" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.notification_templates_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_api_audit_logs; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_api_audit_logs" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "username" character varying,
  "ip_address" character varying,
  "geo_location" jsonb,
  "device_info" jsonb,
  "referer" character varying,
  "app_version" character varying,
  "http_method" character varying,
  "path" character varying,
  "request_uri" character varying,
  "api_module" character varying,
  "api_operation" character varying,
  "api_description" character varying,
  "request_id" character varying,
  "trace_id" character varying,
  "span_id" character varying,
  "latency_ms" bigint,
  "success" boolean,
  "status_code" bigint,
  "reason" character varying,
  "request_header" character varying,
  "request_body" character varying,
  "response" character varying,
  "log_hash" character varying,
  "signature" bytea
);
-- Name: TABLE sys_api_audit_logs; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_api_audit_logs IS 'API审计日志表';
-- Name: COLUMN sys_api_audit_logs.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.id IS 'id';
-- Name: COLUMN sys_api_audit_logs.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.created_at IS '创建时间';
-- Name: COLUMN sys_api_audit_logs.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.tenant_id IS '租户ID';
-- Name: COLUMN sys_api_audit_logs.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.user_id IS '操作者用户ID';
-- Name: COLUMN sys_api_audit_logs.username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.username IS '操作者账号名';
-- Name: COLUMN sys_api_audit_logs.ip_address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.ip_address IS 'IP地址';
-- Name: COLUMN sys_api_audit_logs.geo_location; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.geo_location IS '地理位置(来自IP库)';
-- Name: COLUMN sys_api_audit_logs.device_info; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.device_info IS '设备信息';
-- Name: COLUMN sys_api_audit_logs.referer; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.referer IS '请求来源URL';
-- Name: COLUMN sys_api_audit_logs.app_version; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.app_version IS '客户端版本号';
-- Name: COLUMN sys_api_audit_logs.http_method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.http_method IS 'HTTP请求方法';
-- Name: COLUMN sys_api_audit_logs.path; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.path IS '请求路径';
-- Name: COLUMN sys_api_audit_logs.request_uri; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.request_uri IS '完整请求URI';
-- Name: COLUMN sys_api_audit_logs.api_module; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.api_module IS 'API所属业务模块';
-- Name: COLUMN sys_api_audit_logs.api_operation; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.api_operation IS 'API业务操作';
-- Name: COLUMN sys_api_audit_logs.api_description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.api_description IS 'API功能描述';
-- Name: COLUMN sys_api_audit_logs.request_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.request_id IS '请求ID';
-- Name: COLUMN sys_api_audit_logs.trace_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.trace_id IS '全局链路追踪ID';
-- Name: COLUMN sys_api_audit_logs.span_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.span_id IS '当前跨度ID';
-- Name: COLUMN sys_api_audit_logs.latency_ms; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.latency_ms IS '操作耗时';
-- Name: COLUMN sys_api_audit_logs.success; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.success IS '操作结果';
-- Name: COLUMN sys_api_audit_logs.status_code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.status_code IS 'HTTP状态码';
-- Name: COLUMN sys_api_audit_logs.reason; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.reason IS '操作失败原因';
-- Name: COLUMN sys_api_audit_logs.request_header; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.request_header IS '请求头';
-- Name: COLUMN sys_api_audit_logs.request_body; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.request_body IS '请求体';
-- Name: COLUMN sys_api_audit_logs.response; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.response IS '响应信息';
-- Name: COLUMN sys_api_audit_logs.log_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.log_hash IS '日志内容哈希（SHA256，十六进制字符串）';
-- Name: COLUMN sys_api_audit_logs.signature; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_audit_logs.signature IS '日志数字签名';
-- Name: sys_api_audit_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_api_audit_logs" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_api_audit_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_api_tokens; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_api_tokens" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "remark" character varying,
  "tenant_id" bigint DEFAULT 0,
  "name" character varying NOT NULL,
  "token_hash" character varying NOT NULL,
  "token_prefix" character varying NOT NULL,
  "scopes" jsonb NOT NULL,
  "status" character varying DEFAULT 'ENABLED'::character varying,
  "expires_at" timestamp with time zone,
  "last_used_at" timestamp with time zone
);
-- Name: TABLE sys_api_tokens; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_api_tokens IS 'Scoped 管理 API 令牌表';
-- Name: COLUMN sys_api_tokens.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.id IS 'id';
-- Name: COLUMN sys_api_tokens.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.created_at IS '创建时间';
-- Name: COLUMN sys_api_tokens.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.updated_at IS '更新时间';
-- Name: COLUMN sys_api_tokens.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.deleted_at IS '删除时间';
-- Name: COLUMN sys_api_tokens.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.remark IS '备注';
-- Name: COLUMN sys_api_tokens.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.tenant_id IS '租户ID';
-- Name: COLUMN sys_api_tokens.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.name IS '令牌名称（用途说明）';
-- Name: COLUMN sys_api_tokens.token_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.token_hash IS '令牌 SHA-256 摘要（hex；明文不落库）';
-- Name: COLUMN sys_api_tokens.token_prefix; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.token_prefix IS '令牌明文前缀片段（辨认用，不含可推导明文的完整信息）';
-- Name: COLUMN sys_api_tokens.scopes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.scopes IS '授权 scope 集合（权限码数组）';
-- Name: COLUMN sys_api_tokens.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.status IS '令牌状态';
-- Name: COLUMN sys_api_tokens.expires_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.expires_at IS '过期时间（空=永不过期）';
-- Name: COLUMN sys_api_tokens.last_used_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_api_tokens.last_used_at IS '最近一次用于鉴权的时间';
-- Name: sys_api_tokens_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_api_tokens" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_api_tokens_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_apis; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_apis" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "description" character varying,
  "module" character varying,
  "module_description" character varying,
  "operation" character varying,
  "path" character varying,
  "method" character varying,
  "scope" character varying DEFAULT 'ADMIN'::character varying
);
-- Name: TABLE sys_apis; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_apis IS 'API资源表';
-- Name: COLUMN sys_apis.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.id IS 'id';
-- Name: COLUMN sys_apis.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.created_at IS '创建时间';
-- Name: COLUMN sys_apis.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.updated_at IS '更新时间';
-- Name: COLUMN sys_apis.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.deleted_at IS '删除时间';
-- Name: COLUMN sys_apis.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.created_by IS '创建者ID';
-- Name: COLUMN sys_apis.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.updated_by IS '更新者ID';
-- Name: COLUMN sys_apis.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.deleted_by IS '删除者ID';
-- Name: COLUMN sys_apis.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.status IS '状态';
-- Name: COLUMN sys_apis.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.description IS '描述';
-- Name: COLUMN sys_apis.module; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.module IS '所属业务模块';
-- Name: COLUMN sys_apis.module_description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.module_description IS '业务模块描述';
-- Name: COLUMN sys_apis.operation; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.operation IS '接口操作名';
-- Name: COLUMN sys_apis.path; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.path IS '接口路径';
-- Name: COLUMN sys_apis.method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.method IS '请求方法';
-- Name: COLUMN sys_apis.scope; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_apis.scope IS '作用域';
-- Name: sys_apis_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_apis" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_apis_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_data_access_audit_logs; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_data_access_audit_logs" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "username" character varying,
  "ip_address" character varying,
  "geo_location" jsonb,
  "device_info" jsonb,
  "request_id" character varying,
  "trace_id" character varying,
  "data_source" character varying,
  "table_name" character varying,
  "data_id" character varying,
  "access_type" character varying,
  "sql_digest" character varying,
  "sql_text" character varying,
  "affected_rows" bigint,
  "latency_ms" bigint,
  "success" boolean,
  "sensitive_level" character varying,
  "data_masked" boolean,
  "masking_rules" character varying,
  "business_purpose" character varying,
  "data_category" character varying,
  "db_user" character varying,
  "log_hash" character varying,
  "signature" bytea
);
-- Name: TABLE sys_data_access_audit_logs; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_data_access_audit_logs IS '数据访问审计日志表';
-- Name: COLUMN sys_data_access_audit_logs.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.id IS 'id';
-- Name: COLUMN sys_data_access_audit_logs.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.created_at IS '创建时间';
-- Name: COLUMN sys_data_access_audit_logs.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.tenant_id IS '租户ID';
-- Name: COLUMN sys_data_access_audit_logs.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.user_id IS '操作者用户ID';
-- Name: COLUMN sys_data_access_audit_logs.username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.username IS '操作者账号名';
-- Name: COLUMN sys_data_access_audit_logs.ip_address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.ip_address IS 'IP地址';
-- Name: COLUMN sys_data_access_audit_logs.geo_location; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.geo_location IS '地理位置(来自IP库)';
-- Name: COLUMN sys_data_access_audit_logs.device_info; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.device_info IS '设备信息';
-- Name: COLUMN sys_data_access_audit_logs.request_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.request_id IS '全局请求ID';
-- Name: COLUMN sys_data_access_audit_logs.trace_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.trace_id IS '全局链路追踪ID';
-- Name: COLUMN sys_data_access_audit_logs.data_source; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.data_source IS '数据源类型';
-- Name: COLUMN sys_data_access_audit_logs.table_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.table_name IS '数据表名';
-- Name: COLUMN sys_data_access_audit_logs.data_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.data_id IS '数据主键ID';
-- Name: COLUMN sys_data_access_audit_logs.access_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.access_type IS '数据访问类型';
-- Name: COLUMN sys_data_access_audit_logs.sql_digest; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.sql_digest IS '执行的SQL语句摘要';
-- Name: COLUMN sys_data_access_audit_logs.sql_text; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.sql_text IS '执行的SQL语句';
-- Name: COLUMN sys_data_access_audit_logs.affected_rows; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.affected_rows IS '影响行数';
-- Name: COLUMN sys_data_access_audit_logs.latency_ms; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.latency_ms IS '延迟时间（毫秒）';
-- Name: COLUMN sys_data_access_audit_logs.success; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.success IS '操作结果';
-- Name: COLUMN sys_data_access_audit_logs.sensitive_level; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.sensitive_level IS '数据敏感级别';
-- Name: COLUMN sys_data_access_audit_logs.data_masked; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.data_masked IS '是否已脱敏';
-- Name: COLUMN sys_data_access_audit_logs.masking_rules; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.masking_rules IS '脱敏规则';
-- Name: COLUMN sys_data_access_audit_logs.business_purpose; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.business_purpose IS '业务处理目的';
-- Name: COLUMN sys_data_access_audit_logs.data_category; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.data_category IS '数据分类标签';
-- Name: COLUMN sys_data_access_audit_logs.db_user; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.db_user IS '数据库用户';
-- Name: COLUMN sys_data_access_audit_logs.log_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.log_hash IS '日志内容哈希（SHA256，十六进制字符串）';
-- Name: COLUMN sys_data_access_audit_logs.signature; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_data_access_audit_logs.signature IS '日志数字签名';
-- Name: sys_data_access_audit_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_data_access_audit_logs" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_data_access_audit_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_dict_entries; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_dict_entries" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "sort_order" bigint DEFAULT 0,
  "is_enabled" boolean DEFAULT true,
  "tenant_id" bigint DEFAULT 0,
  "entry_value" character varying NOT NULL,
  "numeric_value" integer,
  "type_id" bigint
);
-- Name: TABLE sys_dict_entries; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_dict_entries IS '字典项表';
-- Name: COLUMN sys_dict_entries.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.id IS 'id';
-- Name: COLUMN sys_dict_entries.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.created_at IS '创建时间';
-- Name: COLUMN sys_dict_entries.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.updated_at IS '更新时间';
-- Name: COLUMN sys_dict_entries.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.deleted_at IS '删除时间';
-- Name: COLUMN sys_dict_entries.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.created_by IS '创建者ID';
-- Name: COLUMN sys_dict_entries.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.updated_by IS '更新者ID';
-- Name: COLUMN sys_dict_entries.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.deleted_by IS '删除者ID';
-- Name: COLUMN sys_dict_entries.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_dict_entries.is_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.is_enabled IS '是否启用';
-- Name: COLUMN sys_dict_entries.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.tenant_id IS '租户ID';
-- Name: COLUMN sys_dict_entries.entry_value; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.entry_value IS '字典项的实际值';
-- Name: COLUMN sys_dict_entries.numeric_value; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entries.numeric_value IS '数值型值';
-- Name: sys_dict_entries_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_dict_entries" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_dict_entries_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_dict_entry_i18n; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_dict_entry_i18n" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "description" character varying,
  "sort_order" bigint DEFAULT 0,
  "tenant_id" bigint DEFAULT 0,
  "language_code" character varying,
  "entry_label" character varying,
  "entry_id" bigint
);
-- Name: TABLE sys_dict_entry_i18n; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_dict_entry_i18n IS '字典项翻译表';
-- Name: COLUMN sys_dict_entry_i18n.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.id IS 'id';
-- Name: COLUMN sys_dict_entry_i18n.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.created_at IS '创建时间';
-- Name: COLUMN sys_dict_entry_i18n.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.updated_at IS '更新时间';
-- Name: COLUMN sys_dict_entry_i18n.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.deleted_at IS '删除时间';
-- Name: COLUMN sys_dict_entry_i18n.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.created_by IS '创建者ID';
-- Name: COLUMN sys_dict_entry_i18n.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.updated_by IS '更新者ID';
-- Name: COLUMN sys_dict_entry_i18n.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.deleted_by IS '删除者ID';
-- Name: COLUMN sys_dict_entry_i18n.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.description IS '描述';
-- Name: COLUMN sys_dict_entry_i18n.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_dict_entry_i18n.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.tenant_id IS '租户ID';
-- Name: COLUMN sys_dict_entry_i18n.language_code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.language_code IS '语言代码';
-- Name: COLUMN sys_dict_entry_i18n.entry_label; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_entry_i18n.entry_label IS '字典项的显示标签';
-- Name: sys_dict_entry_i18n_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_dict_entry_i18n" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_dict_entry_i18n_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_dict_types; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_dict_types" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "is_enabled" boolean DEFAULT true,
  "sort_order" bigint DEFAULT 0,
  "tenant_id" bigint DEFAULT 0,
  "type_code" character varying,
  "type_name" character varying
);
-- Name: TABLE sys_dict_types; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_dict_types IS '字典类型表';
-- Name: COLUMN sys_dict_types.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.id IS 'id';
-- Name: COLUMN sys_dict_types.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.created_at IS '创建时间';
-- Name: COLUMN sys_dict_types.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.updated_at IS '更新时间';
-- Name: COLUMN sys_dict_types.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.deleted_at IS '删除时间';
-- Name: COLUMN sys_dict_types.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.created_by IS '创建者ID';
-- Name: COLUMN sys_dict_types.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.updated_by IS '更新者ID';
-- Name: COLUMN sys_dict_types.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.deleted_by IS '删除者ID';
-- Name: COLUMN sys_dict_types.is_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.is_enabled IS '是否启用';
-- Name: COLUMN sys_dict_types.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_dict_types.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.tenant_id IS '租户ID';
-- Name: COLUMN sys_dict_types.type_code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.type_code IS '字典类型唯一编码';
-- Name: COLUMN sys_dict_types.type_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dict_types.type_name IS '字典类型名称（中文，仅后台用）';
-- Name: sys_dict_types_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_dict_types" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_dict_types_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_dynamic_groups; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_dynamic_groups" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "name" character varying,
  "code" character varying,
  "description" character varying,
  "rule" character varying,
  "role_id" bigint,
  "status" character varying DEFAULT 'ENABLED'::character varying,
  "last_reconciled_at" timestamp with time zone,
  "member_count" integer DEFAULT 0,
  "tenant_id" bigint
);
-- Name: TABLE sys_dynamic_groups; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_dynamic_groups IS '动态组表';
-- Name: COLUMN sys_dynamic_groups.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.id IS 'id';
-- Name: COLUMN sys_dynamic_groups.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.created_at IS '创建时间';
-- Name: COLUMN sys_dynamic_groups.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.updated_at IS '更新时间';
-- Name: COLUMN sys_dynamic_groups.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.deleted_at IS '删除时间';
-- Name: COLUMN sys_dynamic_groups.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.created_by IS '创建者ID';
-- Name: COLUMN sys_dynamic_groups.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.updated_by IS '更新者ID';
-- Name: COLUMN sys_dynamic_groups.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.deleted_by IS '删除者ID';
-- Name: COLUMN sys_dynamic_groups.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.name IS '动态组名称';
-- Name: COLUMN sys_dynamic_groups.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.code IS '动态组编码';
-- Name: COLUMN sys_dynamic_groups.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.description IS '描述';
-- Name: COLUMN sys_dynamic_groups.rule; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.rule IS '成员规则（JSON）';
-- Name: COLUMN sys_dynamic_groups.role_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.role_id IS '命中后自动绑定的角色ID';
-- Name: COLUMN sys_dynamic_groups.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.status IS '状态';
-- Name: COLUMN sys_dynamic_groups.last_reconciled_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.last_reconciled_at IS '上次重算时间';
-- Name: COLUMN sys_dynamic_groups.member_count; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.member_count IS '上次重算命中的成员数';
-- Name: COLUMN sys_dynamic_groups.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_dynamic_groups.tenant_id IS '租户ID（0=平台级）';
-- Name: sys_dynamic_groups_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_dynamic_groups" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_dynamic_groups_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_hook_deliveries; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_hook_deliveries" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "event_type" character varying,
  "action" character varying,
  "actor_id" bigint,
  "subject_id" bigint,
  "success" boolean DEFAULT false,
  "error" character varying,
  "duration_ms" bigint DEFAULT 0
);
-- Name: TABLE sys_hook_deliveries; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_hook_deliveries IS 'Hook/Action 派发记录表';
-- Name: COLUMN sys_hook_deliveries.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.id IS 'id';
-- Name: COLUMN sys_hook_deliveries.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.created_at IS '创建时间';
-- Name: COLUMN sys_hook_deliveries.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.tenant_id IS '租户ID';
-- Name: COLUMN sys_hook_deliveries.event_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.event_type IS '事件类型（user_created 等）';
-- Name: COLUMN sys_hook_deliveries.action; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.action IS '动作名（注册的钩子动作）';
-- Name: COLUMN sys_hook_deliveries.actor_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.actor_id IS '触发事件的用户（操作者/登录者）';
-- Name: COLUMN sys_hook_deliveries.subject_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.subject_id IS '事件主体（被操作对象ID）';
-- Name: COLUMN sys_hook_deliveries.success; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.success IS '动作执行是否成功';
-- Name: COLUMN sys_hook_deliveries.error; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.error IS '失败原因（成功为空）';
-- Name: COLUMN sys_hook_deliveries.duration_ms; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_hook_deliveries.duration_ms IS '执行耗时（毫秒）';
-- Name: sys_hook_deliveries_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_hook_deliveries" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_hook_deliveries_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_identity_providers; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_identity_providers" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "name" character varying NOT NULL,
  "type" character varying NOT NULL,
  "display_name" character varying,
  "icon_url" character varying,
  "config" character varying,
  "email_domains" jsonb,
  "enabled" boolean DEFAULT true NOT NULL,
  "sort_order" integer DEFAULT 0 NOT NULL
);
-- Name: TABLE sys_identity_providers; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_identity_providers IS '外部身份源（联邦登录）表';
-- Name: COLUMN sys_identity_providers.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.id IS 'id';
-- Name: COLUMN sys_identity_providers.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.created_at IS '创建时间';
-- Name: COLUMN sys_identity_providers.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.updated_at IS '更新时间';
-- Name: COLUMN sys_identity_providers.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.deleted_at IS '删除时间';
-- Name: COLUMN sys_identity_providers.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.tenant_id IS '租户ID';
-- Name: COLUMN sys_identity_providers.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.name IS '身份源唯一标识（小写，如 github / corporate-oidc / corp-saml）';
-- Name: COLUMN sys_identity_providers.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.type IS '身份源类型：oidc / oauth2 / saml';
-- Name: COLUMN sys_identity_providers.display_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.display_name IS '登录页展示名（如「企业 SSO」「GitHub」）';
-- Name: COLUMN sys_identity_providers.icon_url; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.icon_url IS '登录页图标地址';
-- Name: COLUMN sys_identity_providers.config; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.config IS '类型专属配置（JSON）';
-- Name: COLUMN sys_identity_providers.email_domains; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.email_domains IS '邮箱域名→本身份源自动路由（Home Realm Discovery；如 corp.example.com）';
-- Name: COLUMN sys_identity_providers.enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.enabled IS '是否启用（未启用不在登录页展示）';
-- Name: COLUMN sys_identity_providers.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_identity_providers.sort_order IS '登录页展示排序（升序）';
-- Name: sys_identity_providers_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_identity_providers" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_identity_providers_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_languages; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_languages" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "sort_order" bigint DEFAULT 0,
  "is_enabled" boolean DEFAULT true,
  "language_code" character varying,
  "language_name" character varying,
  "native_name" character varying,
  "is_default" boolean DEFAULT false
);
-- Name: TABLE sys_languages; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_languages IS '语言表';
-- Name: COLUMN sys_languages.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.id IS 'id';
-- Name: COLUMN sys_languages.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.created_at IS '创建时间';
-- Name: COLUMN sys_languages.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.updated_at IS '更新时间';
-- Name: COLUMN sys_languages.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.deleted_at IS '删除时间';
-- Name: COLUMN sys_languages.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.created_by IS '创建者ID';
-- Name: COLUMN sys_languages.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.updated_by IS '更新者ID';
-- Name: COLUMN sys_languages.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.deleted_by IS '删除者ID';
-- Name: COLUMN sys_languages.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_languages.is_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.is_enabled IS '是否启用';
-- Name: COLUMN sys_languages.language_code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.language_code IS '标准语言代码';
-- Name: COLUMN sys_languages.language_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.language_name IS '语言名称';
-- Name: COLUMN sys_languages.native_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.native_name IS '本地语言名称';
-- Name: COLUMN sys_languages.is_default; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_languages.is_default IS '是否为默认语言';
-- Name: sys_languages_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_languages" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_languages_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_login_audit_logs; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_login_audit_logs" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "username" character varying,
  "ip_address" character varying,
  "geo_location" jsonb,
  "session_id" character varying,
  "device_info" jsonb,
  "request_id" character varying,
  "trace_id" character varying,
  "action_type" character varying,
  "status" character varying,
  "login_method" character varying,
  "failure_reason" character varying,
  "mfa_status" character varying,
  "risk_score" bigint,
  "risk_level" character varying,
  "risk_factors" jsonb,
  "log_hash" character varying,
  "signature" bytea
);
-- Name: TABLE sys_login_audit_logs; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_login_audit_logs IS '登录审计日志表';
-- Name: COLUMN sys_login_audit_logs.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.id IS 'id';
-- Name: COLUMN sys_login_audit_logs.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.created_at IS '创建时间';
-- Name: COLUMN sys_login_audit_logs.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.tenant_id IS '租户ID';
-- Name: COLUMN sys_login_audit_logs.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.user_id IS '操作者用户ID';
-- Name: COLUMN sys_login_audit_logs.username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.username IS '操作者账号名';
-- Name: COLUMN sys_login_audit_logs.ip_address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.ip_address IS 'IP地址';
-- Name: COLUMN sys_login_audit_logs.geo_location; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.geo_location IS '地理位置(来自IP库)';
-- Name: COLUMN sys_login_audit_logs.session_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.session_id IS '会话ID';
-- Name: COLUMN sys_login_audit_logs.device_info; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.device_info IS '设备信息';
-- Name: COLUMN sys_login_audit_logs.request_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.request_id IS '全局请求ID';
-- Name: COLUMN sys_login_audit_logs.trace_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.trace_id IS '全局链路追踪ID';
-- Name: COLUMN sys_login_audit_logs.action_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.action_type IS '事件动作类型';
-- Name: COLUMN sys_login_audit_logs.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.status IS '操作结果状态';
-- Name: COLUMN sys_login_audit_logs.login_method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.login_method IS '登录方式';
-- Name: COLUMN sys_login_audit_logs.failure_reason; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.failure_reason IS '失败原因';
-- Name: COLUMN sys_login_audit_logs.mfa_status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.mfa_status IS 'MFA状态';
-- Name: COLUMN sys_login_audit_logs.risk_score; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.risk_score IS '风险评分（0-100，分值越高风险越大）';
-- Name: COLUMN sys_login_audit_logs.risk_level; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.risk_level IS '风险等级（高风险需实时告警）';
-- Name: COLUMN sys_login_audit_logs.risk_factors; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.risk_factors IS '风险因素（ISO 27001标准，如：异地登录/新设备/密码尝试次数过多）';
-- Name: COLUMN sys_login_audit_logs.log_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.log_hash IS '日志内容哈希（SHA256，十六进制字符串）';
-- Name: COLUMN sys_login_audit_logs.signature; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_audit_logs.signature IS '日志数字签名';
-- Name: sys_login_audit_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_login_audit_logs" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_login_audit_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_login_policies; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_login_policies" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint DEFAULT 0,
  "target_id" bigint,
  "value" character varying,
  "reason" character varying,
  "type" character varying DEFAULT 'BLACKLIST'::character varying,
  "method" character varying DEFAULT 'IP'::character varying
);
-- Name: TABLE sys_login_policies; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_login_policies IS '登录策略表';
-- Name: COLUMN sys_login_policies.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.id IS 'id';
-- Name: COLUMN sys_login_policies.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.created_at IS '创建时间';
-- Name: COLUMN sys_login_policies.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.updated_at IS '更新时间';
-- Name: COLUMN sys_login_policies.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.deleted_at IS '删除时间';
-- Name: COLUMN sys_login_policies.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.created_by IS '创建者ID';
-- Name: COLUMN sys_login_policies.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.updated_by IS '更新者ID';
-- Name: COLUMN sys_login_policies.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.deleted_by IS '删除者ID';
-- Name: COLUMN sys_login_policies.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.tenant_id IS '租户ID';
-- Name: COLUMN sys_login_policies.target_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.target_id IS '目标用户ID';
-- Name: COLUMN sys_login_policies.value; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.value IS '限制值（如IP地址、MAC地址或地区代码）';
-- Name: COLUMN sys_login_policies.reason; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.reason IS '限制原因';
-- Name: COLUMN sys_login_policies.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.type IS '限制类型';
-- Name: COLUMN sys_login_policies.method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_login_policies.method IS '限制方式';
-- Name: sys_login_policies_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_login_policies" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_login_policies_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_menus; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_menus" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "remark" character varying,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "type" character varying DEFAULT 'MENU'::character varying,
  "path" character varying DEFAULT ''::character varying,
  "redirect" character varying,
  "alias" character varying,
  "name" character varying,
  "component" character varying DEFAULT ''::character varying,
  "meta" jsonb,
  "parent_id" bigint
);
-- Name: TABLE sys_menus; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_menus IS '菜单资源表';
-- Name: COLUMN sys_menus.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.id IS 'id';
-- Name: COLUMN sys_menus.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.created_at IS '创建时间';
-- Name: COLUMN sys_menus.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.updated_at IS '更新时间';
-- Name: COLUMN sys_menus.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.deleted_at IS '删除时间';
-- Name: COLUMN sys_menus.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.created_by IS '创建者ID';
-- Name: COLUMN sys_menus.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.updated_by IS '更新者ID';
-- Name: COLUMN sys_menus.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.deleted_by IS '删除者ID';
-- Name: COLUMN sys_menus.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.remark IS '备注';
-- Name: COLUMN sys_menus.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.status IS '状态';
-- Name: COLUMN sys_menus.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.type IS '菜单类型 CATALOG: 目录 MENU: 菜单 BUTTON: 按钮 EMBEDDED: 内嵌 LINK: 外链';
-- Name: COLUMN sys_menus.path; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.path IS '路径,当其类型为''按钮''的时候对应的数据操作名,例如:/identity.service.v1.UserService/Login';
-- Name: COLUMN sys_menus.redirect; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.redirect IS '重定向地址';
-- Name: COLUMN sys_menus.alias; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.alias IS '路由别名';
-- Name: COLUMN sys_menus.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.name IS '路由命名，然后我们可以使用 name 而不是 path 来传递 to 属性给 <router-link>。';
-- Name: COLUMN sys_menus.component; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.component IS '前端页面组件';
-- Name: COLUMN sys_menus.meta; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.meta IS '路由元信息';
-- Name: COLUMN sys_menus.parent_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_menus.parent_id IS '父节点ID';
-- Name: sys_menus_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_menus" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_menus_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_monitor_alert_rules; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_monitor_alert_rules" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "is_enabled" boolean DEFAULT true,
  "remark" character varying,
  "name" character varying NOT NULL,
  "metric" character varying DEFAULT 'METRIC_FAILED_LOGINS'::character varying,
  "comparator" character varying DEFAULT 'COMPARATOR_GTE'::character varying,
  "threshold" integer DEFAULT 0 NOT NULL,
  "window_minutes" integer DEFAULT 60 NOT NULL,
  "severity" character varying DEFAULT 'SEVERITY_WARNING'::character varying,
  "cooldown_minutes" integer DEFAULT 60 NOT NULL,
  "last_fired_at" timestamp with time zone,
  "recipient_user_id" bigint DEFAULT 0 NOT NULL
);
-- Name: TABLE sys_monitor_alert_rules; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_monitor_alert_rules IS '监控告警规则表（指标阈值判定 + 冷却去重）';
-- Name: COLUMN sys_monitor_alert_rules.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.id IS 'id';
-- Name: COLUMN sys_monitor_alert_rules.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.created_at IS '创建时间';
-- Name: COLUMN sys_monitor_alert_rules.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.updated_at IS '更新时间';
-- Name: COLUMN sys_monitor_alert_rules.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.deleted_at IS '删除时间';
-- Name: COLUMN sys_monitor_alert_rules.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.created_by IS '创建者ID';
-- Name: COLUMN sys_monitor_alert_rules.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.updated_by IS '更新者ID';
-- Name: COLUMN sys_monitor_alert_rules.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.deleted_by IS '删除者ID';
-- Name: COLUMN sys_monitor_alert_rules.is_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.is_enabled IS '是否启用';
-- Name: COLUMN sys_monitor_alert_rules.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.remark IS '备注';
-- Name: COLUMN sys_monitor_alert_rules.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.name IS '规则名';
-- Name: COLUMN sys_monitor_alert_rules.metric; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.metric IS '监控指标';
-- Name: COLUMN sys_monitor_alert_rules.comparator; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.comparator IS '比较器';
-- Name: COLUMN sys_monitor_alert_rules.threshold; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.threshold IS '阈值';
-- Name: COLUMN sys_monitor_alert_rules.window_minutes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.window_minutes IS '统计窗口（分钟；ACTIVE_SESSIONS 忽略）';
-- Name: COLUMN sys_monitor_alert_rules.severity; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.severity IS '告警严重级别';
-- Name: COLUMN sys_monitor_alert_rules.cooldown_minutes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.cooldown_minutes IS '告警冷却（分钟）';
-- Name: COLUMN sys_monitor_alert_rules.last_fired_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.last_fired_at IS '上次触发时间（冷却判断依据）';
-- Name: COLUMN sys_monitor_alert_rules.recipient_user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_monitor_alert_rules.recipient_user_id IS '接收人用户 ID（0 = 平台管理员 admin）';
-- Name: sys_monitor_alert_rules_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_monitor_alert_rules" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_monitor_alert_rules_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_notification_channels; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_notification_channels" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "remark" character varying,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "name" character varying NOT NULL,
  "type" character varying DEFAULT 'EMAIL'::character varying NOT NULL,
  "smtp_host" character varying,
  "smtp_port" bigint,
  "smtp_username" character varying,
  "smtp_password" character varying,
  "smtp_from" character varying,
  "smtp_from_name" character varying,
  "smtp_tls" character varying DEFAULT 'START_TLS'::character varying,
  "webhook_url" character varying,
  "webhook_secret" character varying,
  "webhook_sign_style" character varying DEFAULT 'CUSTOM'::character varying,
  "webhook_payload_template" character varying,
  "sms_provider" character varying DEFAULT 'ALIYUN'::character varying,
  "sms_access_key_id" character varying,
  "sms_access_secret" character varying,
  "sms_sign_name" character varying,
  "sms_template_code" character varying,
  "sms_app_id" character varying,
  "sms_region" character varying
);
-- Name: TABLE sys_notification_channels; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_notification_channels IS '通知渠道表';
-- Name: COLUMN sys_notification_channels.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.id IS 'id';
-- Name: COLUMN sys_notification_channels.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.created_at IS '创建时间';
-- Name: COLUMN sys_notification_channels.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.updated_at IS '更新时间';
-- Name: COLUMN sys_notification_channels.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.deleted_at IS '删除时间';
-- Name: COLUMN sys_notification_channels.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.created_by IS '创建者ID';
-- Name: COLUMN sys_notification_channels.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.updated_by IS '更新者ID';
-- Name: COLUMN sys_notification_channels.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.deleted_by IS '删除者ID';
-- Name: COLUMN sys_notification_channels.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.remark IS '备注';
-- Name: COLUMN sys_notification_channels.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.status IS '状态';
-- Name: COLUMN sys_notification_channels.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.name IS '渠道名称';
-- Name: COLUMN sys_notification_channels.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.type IS '渠道类型（EMAIL / WEBHOOK / SMS）';
-- Name: COLUMN sys_notification_channels.smtp_host; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.smtp_host IS 'SMTP 服务器地址';
-- Name: COLUMN sys_notification_channels.smtp_port; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.smtp_port IS 'SMTP 端口（25/465/587）';
-- Name: COLUMN sys_notification_channels.smtp_username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.smtp_username IS 'SMTP 用户名';
-- Name: COLUMN sys_notification_channels.smtp_password; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.smtp_password IS 'SMTP 密码/授权码（EncryptIfNeeded 加密存储）';
-- Name: COLUMN sys_notification_channels.smtp_from; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.smtp_from IS '发件人地址';
-- Name: COLUMN sys_notification_channels.smtp_from_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.smtp_from_name IS '发件人显示名（如 GoWind，收件客户端直接显示该名）';
-- Name: COLUMN sys_notification_channels.smtp_tls; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.smtp_tls IS '加密方式';
-- Name: COLUMN sys_notification_channels.webhook_url; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.webhook_url IS 'Webhook 回调地址（仅 WEBHOOK 渠道）';
-- Name: COLUMN sys_notification_channels.webhook_secret; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.webhook_secret IS 'Webhook 签名密钥（EncryptIfNeeded 加密存储，仅 WEBHOOK 渠道）';
-- Name: COLUMN sys_notification_channels.webhook_sign_style; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.webhook_sign_style IS 'Webhook 出站风格（签名位置/算法与应答判据，仅 WEBHOOK 渠道）';
-- Name: COLUMN sys_notification_channels.webhook_payload_template; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.webhook_payload_template IS 'Webhook 载荷模板（{{占位符}} 渲染；留空则用该风格的内置默认 JSON）';
-- Name: COLUMN sys_notification_channels.sms_provider; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.sms_provider IS '短信服务商（仅 SMS 渠道）';
-- Name: COLUMN sys_notification_channels.sms_access_key_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.sms_access_key_id IS '短信访问密钥 ID（仅 SMS 渠道）';
-- Name: COLUMN sys_notification_channels.sms_access_secret; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.sms_access_secret IS '短信访问密钥 Secret（EncryptIfNeeded 加密存储，仅 SMS 渠道）';
-- Name: COLUMN sys_notification_channels.sms_sign_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.sms_sign_name IS '短信签名（服务商侧已备案的签名名，仅 SMS 渠道）';
-- Name: COLUMN sys_notification_channels.sms_template_code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.sms_template_code IS '短信验证码模板 ID（服务商侧审核通过的模板，仅 SMS 渠道）';
-- Name: COLUMN sys_notification_channels.sms_app_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.sms_app_id IS '短信应用 ID（腾讯云 SmsSdkAppId 必填；阿里云留空）';
-- Name: COLUMN sys_notification_channels.sms_region; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_channels.sms_region IS '服务地域（腾讯云必填如 ap-guangzhou；阿里云留空）';
-- Name: sys_notification_channels_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_notification_channels" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_notification_channels_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_notification_deliveries; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_notification_deliveries" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "event_type" character varying,
  "channel" character varying,
  "channel_id" bigint,
  "recipient_user_id" bigint,
  "related_id" bigint,
  "target" character varying,
  "status" character varying DEFAULT 'SENDING'::character varying,
  "last_error" character varying,
  "request_id" character varying,
  "attempts" bigint DEFAULT 0,
  "sent_at" timestamp with time zone
);
-- Name: TABLE sys_notification_deliveries; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_notification_deliveries IS '通知投递台账表';
-- Name: COLUMN sys_notification_deliveries.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.id IS 'id';
-- Name: COLUMN sys_notification_deliveries.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.created_at IS '创建时间';
-- Name: COLUMN sys_notification_deliveries.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.updated_at IS '更新时间';
-- Name: COLUMN sys_notification_deliveries.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.deleted_at IS '删除时间';
-- Name: COLUMN sys_notification_deliveries.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.created_by IS '创建者ID';
-- Name: COLUMN sys_notification_deliveries.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.updated_by IS '更新者ID';
-- Name: COLUMN sys_notification_deliveries.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.deleted_by IS '删除者ID';
-- Name: COLUMN sys_notification_deliveries.event_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.event_type IS '业务事件类型';
-- Name: COLUMN sys_notification_deliveries.channel; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.channel IS '投递渠道';
-- Name: COLUMN sys_notification_deliveries.channel_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.channel_id IS '实际选中的渠道配置ID';
-- Name: COLUMN sys_notification_deliveries.recipient_user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.recipient_user_id IS '收件用户ID（直发模式可为空）';
-- Name: COLUMN sys_notification_deliveries.related_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.related_id IS '关联业务对象ID（按事件类型解释）';
-- Name: COLUMN sys_notification_deliveries.target; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.target IS '投递目标（脱敏后的地址）';
-- Name: COLUMN sys_notification_deliveries.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.status IS '投递状态';
-- Name: COLUMN sys_notification_deliveries.last_error; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.last_error IS '最近一次失败原因';
-- Name: COLUMN sys_notification_deliveries.request_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.request_id IS '派发请求ID（幂等锚）';
-- Name: COLUMN sys_notification_deliveries.attempts; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.attempts IS '实际尝试投递次数（含首次）';
-- Name: COLUMN sys_notification_deliveries.sent_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_deliveries.sent_at IS '投递完成时间';
-- Name: sys_notification_deliveries_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_notification_deliveries" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_notification_deliveries_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_notification_rules; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_notification_rules" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "is_enabled" boolean DEFAULT true,
  "remark" character varying,
  "event_type" character varying,
  "channel" character varying,
  "is_async" boolean DEFAULT false
);
-- Name: TABLE sys_notification_rules; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_notification_rules IS '通知路由规则表（事件类型 → 渠道）';
-- Name: COLUMN sys_notification_rules.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.id IS 'id';
-- Name: COLUMN sys_notification_rules.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.created_at IS '创建时间';
-- Name: COLUMN sys_notification_rules.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.updated_at IS '更新时间';
-- Name: COLUMN sys_notification_rules.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.deleted_at IS '删除时间';
-- Name: COLUMN sys_notification_rules.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.created_by IS '创建者ID';
-- Name: COLUMN sys_notification_rules.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.updated_by IS '更新者ID';
-- Name: COLUMN sys_notification_rules.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.deleted_by IS '删除者ID';
-- Name: COLUMN sys_notification_rules.is_enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.is_enabled IS '是否启用';
-- Name: COLUMN sys_notification_rules.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.remark IS '备注';
-- Name: COLUMN sys_notification_rules.event_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.event_type IS '业务事件类型';
-- Name: COLUMN sys_notification_rules.channel; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.channel IS '投递渠道';
-- Name: COLUMN sys_notification_rules.is_async; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_notification_rules.is_async IS '是否异步派发（true = 入队 asynq，请求不等投递结论）';
-- Name: sys_notification_rules_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_notification_rules" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_notification_rules_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_oauth_consents; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_oauth_consents" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint NOT NULL,
  "client_id" character varying NOT NULL,
  "scope" character varying,
  "granted_at" timestamp with time zone,
  "revoked_at" timestamp with time zone
);
-- Name: TABLE sys_oauth_consents; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_oauth_consents IS 'OIDC 用户授权同意记录表';
-- Name: COLUMN sys_oauth_consents.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.id IS 'id';
-- Name: COLUMN sys_oauth_consents.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.created_at IS '创建时间';
-- Name: COLUMN sys_oauth_consents.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.updated_at IS '更新时间';
-- Name: COLUMN sys_oauth_consents.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.deleted_at IS '删除时间';
-- Name: COLUMN sys_oauth_consents.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.tenant_id IS '租户ID';
-- Name: COLUMN sys_oauth_consents.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.user_id IS '关联主表的用户ID';
-- Name: COLUMN sys_oauth_consents.client_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.client_id IS '授权客户端 ID（application.client_id）';
-- Name: COLUMN sys_oauth_consents.scope; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.scope IS '已同意的 scope（空格分隔）';
-- Name: COLUMN sys_oauth_consents.granted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.granted_at IS '最近一次同意的时间';
-- Name: COLUMN sys_oauth_consents.revoked_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_oauth_consents.revoked_at IS '撤销时间；为空表示仍有效';
-- Name: sys_oauth_consents_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_oauth_consents" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_oauth_consents_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_operation_audit_logs; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_operation_audit_logs" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "username" character varying,
  "resource_type" character varying,
  "resource_id" character varying,
  "action" character varying,
  "before_data" jsonb,
  "after_data" jsonb,
  "sensitive_level" character varying,
  "request_id" character varying,
  "trace_id" character varying,
  "success" boolean,
  "failure_reason" character varying,
  "ip_address" character varying,
  "geo_location" jsonb,
  "device_info" jsonb,
  "log_hash" character varying,
  "signature" bytea
);
-- Name: TABLE sys_operation_audit_logs; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_operation_audit_logs IS '操作审计日志表';
-- Name: COLUMN sys_operation_audit_logs.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.id IS 'id';
-- Name: COLUMN sys_operation_audit_logs.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.created_at IS '创建时间';
-- Name: COLUMN sys_operation_audit_logs.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.tenant_id IS '租户ID';
-- Name: COLUMN sys_operation_audit_logs.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.user_id IS '操作者用户ID';
-- Name: COLUMN sys_operation_audit_logs.username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.username IS '操作者账号名';
-- Name: COLUMN sys_operation_audit_logs.resource_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.resource_type IS '资源类型';
-- Name: COLUMN sys_operation_audit_logs.resource_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.resource_id IS '资源ID';
-- Name: COLUMN sys_operation_audit_logs.action; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.action IS '动作';
-- Name: COLUMN sys_operation_audit_logs.before_data; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.before_data IS '操作前数据';
-- Name: COLUMN sys_operation_audit_logs.after_data; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.after_data IS '操作后数据';
-- Name: COLUMN sys_operation_audit_logs.sensitive_level; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.sensitive_level IS '数据敏感级别';
-- Name: COLUMN sys_operation_audit_logs.request_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.request_id IS '全局请求ID';
-- Name: COLUMN sys_operation_audit_logs.trace_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.trace_id IS '全局链路追踪ID';
-- Name: COLUMN sys_operation_audit_logs.success; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.success IS '操作结果';
-- Name: COLUMN sys_operation_audit_logs.failure_reason; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.failure_reason IS '失败原因';
-- Name: COLUMN sys_operation_audit_logs.ip_address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.ip_address IS 'IP地址';
-- Name: COLUMN sys_operation_audit_logs.geo_location; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.geo_location IS '地理位置(来自IP库)';
-- Name: COLUMN sys_operation_audit_logs.device_info; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.device_info IS '设备信息';
-- Name: COLUMN sys_operation_audit_logs.log_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.log_hash IS '日志内容哈希（SHA256，十六进制字符串）';
-- Name: COLUMN sys_operation_audit_logs.signature; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_operation_audit_logs.signature IS '日志数字签名';
-- Name: sys_operation_audit_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_operation_audit_logs" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_operation_audit_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_org_units; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_org_units" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "sort_order" bigint DEFAULT 0,
  "tenant_id" bigint DEFAULT 0,
  "remark" character varying,
  "description" character varying,
  "path" character varying,
  "name" character varying NOT NULL,
  "code" character varying,
  "brand_display_name" character varying,
  "brand_primary_color" character varying,
  "idp_filter_json" character varying,
  "leader_id" bigint,
  "type" character varying DEFAULT 'DEPARTMENT'::character varying NOT NULL,
  "business_scopes" jsonb,
  "external_id" character varying,
  "is_legal_entity" boolean DEFAULT false,
  "registration_number" character varying,
  "tax_id" character varying,
  "legal_entity_org_id" bigint,
  "address" character varying,
  "phone" character varying,
  "email" character varying,
  "timezone" character varying,
  "country" character varying,
  "latitude" double precision,
  "longitude" double precision,
  "start_at" timestamp with time zone,
  "end_at" timestamp with time zone,
  "contact_user_id" bigint,
  "permission_tags" jsonb,
  "parent_id" bigint
);
-- Name: TABLE sys_org_units; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_org_units IS '组织单元表';
-- Name: COLUMN sys_org_units.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.id IS 'id';
-- Name: COLUMN sys_org_units.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.created_at IS '创建时间';
-- Name: COLUMN sys_org_units.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.updated_at IS '更新时间';
-- Name: COLUMN sys_org_units.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.deleted_at IS '删除时间';
-- Name: COLUMN sys_org_units.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.created_by IS '创建者ID';
-- Name: COLUMN sys_org_units.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.updated_by IS '更新者ID';
-- Name: COLUMN sys_org_units.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.deleted_by IS '删除者ID';
-- Name: COLUMN sys_org_units.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.status IS '状态';
-- Name: COLUMN sys_org_units.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_org_units.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.tenant_id IS '租户ID';
-- Name: COLUMN sys_org_units.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.remark IS '备注';
-- Name: COLUMN sys_org_units.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.description IS '描述';
-- Name: COLUMN sys_org_units.path; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.path IS '树路径，规范： 根节点: /，非根节点: /1/2/3/（以 / 开头且以 / 结尾）。禁止空字符串（NULL 表示未设置）。';
-- Name: COLUMN sys_org_units.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.name IS '名称';
-- Name: COLUMN sys_org_units.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.code IS '唯一编码（可用于导入/识别）';
-- Name: COLUMN sys_org_units.brand_display_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.brand_display_name IS '组织级登录页展示名（B2B 白标，空则回退租户）';
-- Name: COLUMN sys_org_units.brand_primary_color; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.brand_primary_color IS '组织级登录页主色（B2B 白标，空则回退租户）';
-- Name: COLUMN sys_org_units.idp_filter_json; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.idp_filter_json IS '组织级联邦身份源过滤 JSON 数组（身份源 name 列表；空/缺省=不过滤）';
-- Name: COLUMN sys_org_units.leader_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.leader_id IS '负责人用户ID';
-- Name: COLUMN sys_org_units.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.type IS '组织类型';
-- Name: COLUMN sys_org_units.business_scopes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.business_scopes IS '组织的业务范围/服务条线';
-- Name: COLUMN sys_org_units.external_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.external_id IS '外部系统ID';
-- Name: COLUMN sys_org_units.is_legal_entity; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.is_legal_entity IS '是否为法定主体';
-- Name: COLUMN sys_org_units.registration_number; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.registration_number IS '注册号/统一社会信用代码';
-- Name: COLUMN sys_org_units.tax_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.tax_id IS '税号';
-- Name: COLUMN sys_org_units.legal_entity_org_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.legal_entity_org_id IS '关联的法定主体组织ID';
-- Name: COLUMN sys_org_units.address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.address IS '详细地址';
-- Name: COLUMN sys_org_units.phone; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.phone IS '联系电话';
-- Name: COLUMN sys_org_units.email; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.email IS '联系邮箱';
-- Name: COLUMN sys_org_units.timezone; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.timezone IS '时区';
-- Name: COLUMN sys_org_units.country; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.country IS '国家/地区代码';
-- Name: COLUMN sys_org_units.latitude; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.latitude IS '纬度';
-- Name: COLUMN sys_org_units.longitude; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.longitude IS '经度';
-- Name: COLUMN sys_org_units.start_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.start_at IS '生效时间（UTC）';
-- Name: COLUMN sys_org_units.end_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.end_at IS '结束有效期（UTC）';
-- Name: COLUMN sys_org_units.contact_user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.contact_user_id IS '业务联系人用户ID';
-- Name: COLUMN sys_org_units.permission_tags; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.permission_tags IS '与权限/角色映射的标签';
-- Name: COLUMN sys_org_units.parent_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_org_units.parent_id IS '父节点ID';
-- Name: sys_org_units_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_org_units" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_org_units_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_permission_apis; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_permission_apis" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "permission_id" bigint NOT NULL,
  "path" character varying,
  "method" character varying
);
-- Name: TABLE sys_permission_apis; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_permission_apis IS '权限点与API接口关联表';
-- Name: COLUMN sys_permission_apis.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.id IS 'id';
-- Name: COLUMN sys_permission_apis.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.created_at IS '创建时间';
-- Name: COLUMN sys_permission_apis.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.updated_at IS '更新时间';
-- Name: COLUMN sys_permission_apis.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.deleted_at IS '删除时间';
-- Name: COLUMN sys_permission_apis.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.created_by IS '创建者ID';
-- Name: COLUMN sys_permission_apis.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.updated_by IS '更新者ID';
-- Name: COLUMN sys_permission_apis.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.deleted_by IS '删除者ID';
-- Name: COLUMN sys_permission_apis.permission_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.permission_id IS '权限ID（关联sys_permissions.id）';
-- Name: COLUMN sys_permission_apis.path; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.path IS '接口路径（API身份键绑定快照）';
-- Name: COLUMN sys_permission_apis.method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_apis.method IS '请求方法（API身份键绑定快照）';
-- Name: sys_permission_apis_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_permission_apis" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_permission_apis_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_permission_audit_logs; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_permission_audit_logs" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "operator_id" bigint,
  "target_type" character varying,
  "target_id" character varying,
  "action" character varying,
  "old_value" jsonb,
  "new_value" jsonb,
  "ip_address" character varying NOT NULL,
  "request_id" character varying NOT NULL,
  "reason" character varying NOT NULL,
  "log_hash" character varying,
  "signature" bytea
);
-- Name: TABLE sys_permission_audit_logs; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_permission_audit_logs IS '权限变更审计日志表';
-- Name: COLUMN sys_permission_audit_logs.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.id IS 'id';
-- Name: COLUMN sys_permission_audit_logs.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.created_at IS '创建时间';
-- Name: COLUMN sys_permission_audit_logs.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.tenant_id IS '租户ID';
-- Name: COLUMN sys_permission_audit_logs.operator_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.operator_id IS '操作者 用户ID';
-- Name: COLUMN sys_permission_audit_logs.target_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.target_type IS '目标类型';
-- Name: COLUMN sys_permission_audit_logs.target_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.target_id IS '目标ID';
-- Name: COLUMN sys_permission_audit_logs.action; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.action IS '动作';
-- Name: COLUMN sys_permission_audit_logs.old_value; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.old_value IS '旧值（JSON）';
-- Name: COLUMN sys_permission_audit_logs.new_value; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.new_value IS '新值（JSON）';
-- Name: COLUMN sys_permission_audit_logs.ip_address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.ip_address IS '操作者IP地址';
-- Name: COLUMN sys_permission_audit_logs.request_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.request_id IS '关联全局请求ID';
-- Name: COLUMN sys_permission_audit_logs.reason; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.reason IS '变更原因';
-- Name: COLUMN sys_permission_audit_logs.log_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.log_hash IS '日志内容哈希（SHA256，十六进制字符串）';
-- Name: COLUMN sys_permission_audit_logs.signature; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_audit_logs.signature IS '日志数字签名';
-- Name: sys_permission_audit_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_permission_audit_logs" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_permission_audit_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_permission_groups; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_permission_groups" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "description" character varying,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "sort_order" bigint DEFAULT 0,
  "path" character varying,
  "name" character varying NOT NULL,
  "module" character varying,
  "parent_id" bigint
);
-- Name: TABLE sys_permission_groups; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_permission_groups IS '权限分组表';
-- Name: COLUMN sys_permission_groups.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.id IS 'id';
-- Name: COLUMN sys_permission_groups.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.created_at IS '创建时间';
-- Name: COLUMN sys_permission_groups.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.updated_at IS '更新时间';
-- Name: COLUMN sys_permission_groups.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.deleted_at IS '删除时间';
-- Name: COLUMN sys_permission_groups.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.created_by IS '创建者ID';
-- Name: COLUMN sys_permission_groups.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.updated_by IS '更新者ID';
-- Name: COLUMN sys_permission_groups.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.deleted_by IS '删除者ID';
-- Name: COLUMN sys_permission_groups.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.description IS '描述';
-- Name: COLUMN sys_permission_groups.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.status IS '状态';
-- Name: COLUMN sys_permission_groups.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_permission_groups.path; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.path IS '树路径，规范： 根节点: /，非根节点: /1/2/3/（以 / 开头且以 / 结尾）。禁止空字符串（NULL 表示未设置）。';
-- Name: COLUMN sys_permission_groups.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.name IS '分组名称（如：用户管理、订单操作）';
-- Name: COLUMN sys_permission_groups.module; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.module IS '业务模块标识（如：opm、order、pay）';
-- Name: COLUMN sys_permission_groups.parent_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_groups.parent_id IS '父节点ID';
-- Name: sys_permission_groups_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_permission_groups" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_permission_groups_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_permission_menus; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_permission_menus" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "permission_id" bigint NOT NULL,
  "menu_id" bigint NOT NULL
);
-- Name: TABLE sys_permission_menus; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_permission_menus IS '权限点与前端菜单关联表';
-- Name: COLUMN sys_permission_menus.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.id IS 'id';
-- Name: COLUMN sys_permission_menus.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.created_at IS '创建时间';
-- Name: COLUMN sys_permission_menus.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.updated_at IS '更新时间';
-- Name: COLUMN sys_permission_menus.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.deleted_at IS '删除时间';
-- Name: COLUMN sys_permission_menus.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.created_by IS '创建者ID';
-- Name: COLUMN sys_permission_menus.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.updated_by IS '更新者ID';
-- Name: COLUMN sys_permission_menus.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.deleted_by IS '删除者ID';
-- Name: COLUMN sys_permission_menus.permission_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.permission_id IS '权限ID（关联sys_permissions.id）';
-- Name: COLUMN sys_permission_menus.menu_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_menus.menu_id IS '菜单ID（关联sys_menus.id）';
-- Name: sys_permission_menus_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_permission_menus" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_permission_menus_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_permission_policies; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_permission_policies" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "permission_id" bigint NOT NULL,
  "policy_engine" character varying DEFAULT 'CASBIN'::character varying NOT NULL,
  "definition" jsonb,
  "version" bigint DEFAULT 1 NOT NULL,
  "eval_order" bigint DEFAULT 0 NOT NULL,
  "cache_ttl" bigint DEFAULT 300 NOT NULL
);
-- Name: TABLE sys_permission_policies; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_permission_policies IS '权限点动态策略表';
-- Name: COLUMN sys_permission_policies.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.id IS 'id';
-- Name: COLUMN sys_permission_policies.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.created_at IS '创建时间';
-- Name: COLUMN sys_permission_policies.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.updated_at IS '更新时间';
-- Name: COLUMN sys_permission_policies.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.deleted_at IS '删除时间';
-- Name: COLUMN sys_permission_policies.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.created_by IS '创建者ID';
-- Name: COLUMN sys_permission_policies.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.updated_by IS '更新者ID';
-- Name: COLUMN sys_permission_policies.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.deleted_by IS '删除者ID';
-- Name: COLUMN sys_permission_policies.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.status IS '状态';
-- Name: COLUMN sys_permission_policies.permission_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.permission_id IS '权限ID（关联sys_permissions.id）';
-- Name: COLUMN sys_permission_policies.policy_engine; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.policy_engine IS '策略引擎';
-- Name: COLUMN sys_permission_policies.definition; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.definition IS '策略定义（动态结构）';
-- Name: COLUMN sys_permission_policies.version; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.version IS '策略版本（用于灰度/回滚）';
-- Name: COLUMN sys_permission_policies.eval_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.eval_order IS '评估优先级（越小越先执行）';
-- Name: COLUMN sys_permission_policies.cache_ttl; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permission_policies.cache_ttl IS '结果缓存秒数（0=不缓存）';
-- Name: sys_permission_policies_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_permission_policies" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_permission_policies_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_permissions; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_permissions" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "description" character varying,
  "name" character varying NOT NULL,
  "code" character varying NOT NULL,
  "group_id" bigint
);
-- Name: TABLE sys_permissions; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_permissions IS '权限点表';
-- Name: COLUMN sys_permissions.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.id IS 'id';
-- Name: COLUMN sys_permissions.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.created_at IS '创建时间';
-- Name: COLUMN sys_permissions.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.updated_at IS '更新时间';
-- Name: COLUMN sys_permissions.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.deleted_at IS '删除时间';
-- Name: COLUMN sys_permissions.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.created_by IS '创建者ID';
-- Name: COLUMN sys_permissions.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.updated_by IS '更新者ID';
-- Name: COLUMN sys_permissions.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.deleted_by IS '删除者ID';
-- Name: COLUMN sys_permissions.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.status IS '状态';
-- Name: COLUMN sys_permissions.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.description IS '描述';
-- Name: COLUMN sys_permissions.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.name IS '权限名称（如：删除用户）';
-- Name: COLUMN sys_permissions.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.code IS '权限编码（如：opm:user:delete、order:export）';
-- Name: COLUMN sys_permissions.group_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_permissions.group_id IS '关联权限分组 ID';
-- Name: sys_permissions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_permissions" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_permissions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_policy_evaluation_logs; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_policy_evaluation_logs" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint NOT NULL,
  "membership_id" bigint NOT NULL,
  "permission_id" bigint NOT NULL,
  "policy_id" bigint,
  "request_path" character varying,
  "request_method" character varying,
  "result" boolean DEFAULT false NOT NULL,
  "effect_details" character varying,
  "scope_sql" character varying,
  "ip_address" character varying,
  "trace_id" character varying,
  "evaluation_context" character varying,
  "log_hash" character varying,
  "signature" bytea
);
-- Name: TABLE sys_policy_evaluation_logs; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_policy_evaluation_logs IS '策略评估日志表';
-- Name: COLUMN sys_policy_evaluation_logs.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.id IS 'id';
-- Name: COLUMN sys_policy_evaluation_logs.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.created_at IS '创建时间';
-- Name: COLUMN sys_policy_evaluation_logs.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.tenant_id IS '租户ID';
-- Name: COLUMN sys_policy_evaluation_logs.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.user_id IS '用户ID';
-- Name: COLUMN sys_policy_evaluation_logs.membership_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.membership_id IS '成员身份ID';
-- Name: COLUMN sys_policy_evaluation_logs.permission_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.permission_id IS '权限点ID';
-- Name: COLUMN sys_policy_evaluation_logs.policy_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.policy_id IS '策略ID（可能无策略）';
-- Name: COLUMN sys_policy_evaluation_logs.request_path; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.request_path IS '请求API路径';
-- Name: COLUMN sys_policy_evaluation_logs.request_method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.request_method IS '请求HTTP方法';
-- Name: COLUMN sys_policy_evaluation_logs.result; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.result IS '是否通过';
-- Name: COLUMN sys_policy_evaluation_logs.effect_details; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.effect_details IS '评估详情/拒绝原因';
-- Name: COLUMN sys_policy_evaluation_logs.scope_sql; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.scope_sql IS '生成的SQL条件';
-- Name: COLUMN sys_policy_evaluation_logs.ip_address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.ip_address IS '操作者IP地址';
-- Name: COLUMN sys_policy_evaluation_logs.trace_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.trace_id IS '全局链路追踪ID';
-- Name: COLUMN sys_policy_evaluation_logs.evaluation_context; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.evaluation_context IS '决策上下文快照';
-- Name: COLUMN sys_policy_evaluation_logs.log_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.log_hash IS '日志内容哈希（SHA256，十六进制字符串）';
-- Name: COLUMN sys_policy_evaluation_logs.signature; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_policy_evaluation_logs.signature IS '日志数字签名';
-- Name: sys_policy_evaluation_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_policy_evaluation_logs" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_policy_evaluation_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_positions; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_positions" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "sort_order" bigint DEFAULT 0,
  "remark" character varying,
  "tenant_id" bigint DEFAULT 0,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "name" character varying NOT NULL,
  "code" character varying NOT NULL,
  "org_unit_id" bigint NOT NULL,
  "reports_to_position_id" bigint,
  "description" character varying,
  "job_family" character varying,
  "job_grade" character varying,
  "level" integer,
  "headcount" bigint DEFAULT 0 NOT NULL,
  "is_key_position" boolean DEFAULT false NOT NULL,
  "type" character varying DEFAULT 'REGULAR'::character varying NOT NULL,
  "start_at" timestamp with time zone,
  "end_at" timestamp with time zone
);
-- Name: TABLE sys_positions; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_positions IS '职位表';
-- Name: COLUMN sys_positions.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.id IS 'id';
-- Name: COLUMN sys_positions.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.created_at IS '创建时间';
-- Name: COLUMN sys_positions.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.updated_at IS '更新时间';
-- Name: COLUMN sys_positions.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.deleted_at IS '删除时间';
-- Name: COLUMN sys_positions.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.created_by IS '创建者ID';
-- Name: COLUMN sys_positions.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.updated_by IS '更新者ID';
-- Name: COLUMN sys_positions.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.deleted_by IS '删除者ID';
-- Name: COLUMN sys_positions.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_positions.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.remark IS '备注';
-- Name: COLUMN sys_positions.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.tenant_id IS '租户ID';
-- Name: COLUMN sys_positions.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.status IS '状态';
-- Name: COLUMN sys_positions.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.name IS '职位名称';
-- Name: COLUMN sys_positions.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.code IS '唯一编码';
-- Name: COLUMN sys_positions.org_unit_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.org_unit_id IS '所属组织单元ID';
-- Name: COLUMN sys_positions.reports_to_position_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.reports_to_position_id IS '汇报关系';
-- Name: COLUMN sys_positions.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.description IS '职位描述';
-- Name: COLUMN sys_positions.job_family; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.job_family IS '职类/序列';
-- Name: COLUMN sys_positions.job_grade; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.job_grade IS '职级';
-- Name: COLUMN sys_positions.level; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.level IS '数值化职级';
-- Name: COLUMN sys_positions.headcount; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.headcount IS '编制人数';
-- Name: COLUMN sys_positions.is_key_position; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.is_key_position IS '是否关键岗位';
-- Name: COLUMN sys_positions.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.type IS '岗位类型';
-- Name: COLUMN sys_positions.start_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.start_at IS '生效时间（UTC）';
-- Name: COLUMN sys_positions.end_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_positions.end_at IS '结束有效期（UTC）';
-- Name: sys_positions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_positions" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_positions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_privilege_elevations; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_privilege_elevations" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint,
  "user_id" bigint,
  "role_id" bigint,
  "status" character varying DEFAULT 'PENDING'::character varying,
  "reason" character varying,
  "approve_comment" character varying,
  "approver_id" bigint,
  "approved_at" timestamp with time zone,
  "start_at" timestamp with time zone,
  "expires_at" timestamp with time zone,
  "duration_minutes" integer DEFAULT 60,
  "require_approval" boolean DEFAULT true,
  "notified_at" timestamp with time zone
);
-- Name: TABLE sys_privilege_elevations; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_privilege_elevations IS '特权激活申请表';
-- Name: COLUMN sys_privilege_elevations.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.id IS 'id';
-- Name: COLUMN sys_privilege_elevations.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.created_at IS '创建时间';
-- Name: COLUMN sys_privilege_elevations.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.updated_at IS '更新时间';
-- Name: COLUMN sys_privilege_elevations.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.deleted_at IS '删除时间';
-- Name: COLUMN sys_privilege_elevations.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.created_by IS '创建者ID';
-- Name: COLUMN sys_privilege_elevations.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.updated_by IS '更新者ID';
-- Name: COLUMN sys_privilege_elevations.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.deleted_by IS '删除者ID';
-- Name: COLUMN sys_privilege_elevations.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.tenant_id IS '租户ID';
-- Name: COLUMN sys_privilege_elevations.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.user_id IS '申请人用户ID';
-- Name: COLUMN sys_privilege_elevations.role_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.role_id IS '临时激活的角色ID';
-- Name: COLUMN sys_privilege_elevations.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.status IS '激活状态';
-- Name: COLUMN sys_privilege_elevations.reason; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.reason IS '申请理由';
-- Name: COLUMN sys_privilege_elevations.approve_comment; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.approve_comment IS '审批意见';
-- Name: COLUMN sys_privilege_elevations.approver_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.approver_id IS '审批人用户ID';
-- Name: COLUMN sys_privilege_elevations.approved_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.approved_at IS '审批时间';
-- Name: COLUMN sys_privilege_elevations.start_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.start_at IS '生效时间';
-- Name: COLUMN sys_privilege_elevations.expires_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.expires_at IS '到期时间';
-- Name: COLUMN sys_privilege_elevations.duration_minutes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.duration_minutes IS '申请的最长激活时长（分钟）';
-- Name: COLUMN sys_privilege_elevations.require_approval; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.require_approval IS '是否需要审批';
-- Name: COLUMN sys_privilege_elevations.notified_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_privilege_elevations.notified_at IS '到期提醒发送时间（提醒只发一次；空=未提醒）';
-- Name: sys_privilege_elevations_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_privilege_elevations" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_privilege_elevations_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_relation_tuples; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_relation_tuples" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "object" character varying NOT NULL,
  "relation" character varying NOT NULL,
  "user" character varying NOT NULL,
  "tenant_id" bigint
);
-- Name: TABLE sys_relation_tuples; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_relation_tuples IS '关系元组表（ReBAC）';
-- Name: COLUMN sys_relation_tuples.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.id IS 'id';
-- Name: COLUMN sys_relation_tuples.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.created_at IS '创建时间';
-- Name: COLUMN sys_relation_tuples.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.updated_at IS '更新时间';
-- Name: COLUMN sys_relation_tuples.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.deleted_at IS '删除时间';
-- Name: COLUMN sys_relation_tuples.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.created_by IS '创建者ID';
-- Name: COLUMN sys_relation_tuples.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.updated_by IS '更新者ID';
-- Name: COLUMN sys_relation_tuples.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.deleted_by IS '删除者ID';
-- Name: COLUMN sys_relation_tuples.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.status IS '状态';
-- Name: COLUMN sys_relation_tuples.object; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.object IS '对象（如 document:readme）';
-- Name: COLUMN sys_relation_tuples.relation; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.relation IS '关系（如 viewer/owner/parent/member）';
-- Name: COLUMN sys_relation_tuples."user"; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples."user" IS '主体（如 user:42 / group:eng#member）';
-- Name: COLUMN sys_relation_tuples.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_relation_tuples.tenant_id IS '租户ID（0=平台级）';
-- Name: sys_relation_tuples_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_relation_tuples" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_relation_tuples_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_risk_events; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_risk_events" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "username" character varying,
  "ip" character varying,
  "user_agent" character varying,
  "device_fingerprint" character varying,
  "level" character varying,
  "score" integer DEFAULT 0,
  "reason" character varying,
  "deny" boolean DEFAULT false,
  "require_mfa" boolean DEFAULT false,
  "observe_only" boolean DEFAULT false
);
-- Name: TABLE sys_risk_events; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_risk_events IS '自适应风控判定事件表';
-- Name: COLUMN sys_risk_events.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.id IS 'id';
-- Name: COLUMN sys_risk_events.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.created_at IS '创建时间';
-- Name: COLUMN sys_risk_events.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.tenant_id IS '租户ID';
-- Name: COLUMN sys_risk_events.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.user_id IS '用户ID（预认证探测可为 0）';
-- Name: COLUMN sys_risk_events.username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.username IS '登录标识（用户名/邮箱/手机号）';
-- Name: COLUMN sys_risk_events.ip; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.ip IS '来源 IP';
-- Name: COLUMN sys_risk_events.user_agent; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.user_agent IS '客户端 UA（截断存储）';
-- Name: COLUMN sys_risk_events.device_fingerprint; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.device_fingerprint IS '设备指纹（device_id，可空）';
-- Name: COLUMN sys_risk_events.level; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.level IS '风险等级: none/low/medium/high';
-- Name: COLUMN sys_risk_events.score; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.score IS '评分（社区版评分型评估器；企业版可为 0）';
-- Name: COLUMN sys_risk_events.reason; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.reason IS '命中信号（failed_attempts,distinct_ips,...）';
-- Name: COLUMN sys_risk_events.deny; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.deny IS '本次登录被拒绝';
-- Name: COLUMN sys_risk_events.require_mfa; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.require_mfa IS '本次登录要求增强认证';
-- Name: COLUMN sys_risk_events.observe_only; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_risk_events.observe_only IS '仅观察模式降级（判定命中但放行）';
-- Name: sys_risk_events_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_risk_events" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_risk_events_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_role_metadata; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_role_metadata" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint DEFAULT 0,
  "role_id" bigint,
  "is_template" boolean DEFAULT false,
  "template_for" character varying,
  "template_version" integer DEFAULT 1,
  "last_synced_version" integer,
  "last_synced_at" timestamp with time zone,
  "sync_policy" character varying DEFAULT 'AUTO'::character varying,
  "scope" character varying DEFAULT 'TENANT'::character varying,
  "custom_overrides" jsonb NOT NULL
);
-- Name: TABLE sys_role_metadata; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_role_metadata IS '角色元数据';
-- Name: COLUMN sys_role_metadata.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.id IS 'id';
-- Name: COLUMN sys_role_metadata.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.created_at IS '创建时间';
-- Name: COLUMN sys_role_metadata.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.updated_at IS '更新时间';
-- Name: COLUMN sys_role_metadata.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.deleted_at IS '删除时间';
-- Name: COLUMN sys_role_metadata.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.created_by IS '创建者ID';
-- Name: COLUMN sys_role_metadata.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.updated_by IS '更新者ID';
-- Name: COLUMN sys_role_metadata.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.deleted_by IS '删除者ID';
-- Name: COLUMN sys_role_metadata.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.tenant_id IS '租户ID';
-- Name: COLUMN sys_role_metadata.role_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.role_id IS '角色ID';
-- Name: COLUMN sys_role_metadata.is_template; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.is_template IS '是否是模版';
-- Name: COLUMN sys_role_metadata.template_for; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.template_for IS '模板适用对象';
-- Name: COLUMN sys_role_metadata.template_version; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.template_version IS '模板版本号';
-- Name: COLUMN sys_role_metadata.last_synced_version; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.last_synced_version IS '上次同步的版本号';
-- Name: COLUMN sys_role_metadata.last_synced_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.last_synced_at IS '最后同步时间';
-- Name: COLUMN sys_role_metadata.sync_policy; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.sync_policy IS '同步策略';
-- Name: COLUMN sys_role_metadata.scope; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.scope IS '作用域';
-- Name: COLUMN sys_role_metadata.custom_overrides; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_metadata.custom_overrides IS '租户自定义覆盖项';
-- Name: sys_role_metadata_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_role_metadata" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_role_metadata_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_role_permissions; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_role_permissions" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint DEFAULT 0,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "role_id" bigint NOT NULL,
  "permission_id" bigint NOT NULL,
  "effect" character varying DEFAULT 'ALLOW'::character varying,
  "priority" integer DEFAULT 0
);
-- Name: TABLE sys_role_permissions; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_role_permissions IS '角色与权限关联表';
-- Name: COLUMN sys_role_permissions.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.id IS 'id';
-- Name: COLUMN sys_role_permissions.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.created_at IS '创建时间';
-- Name: COLUMN sys_role_permissions.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.updated_at IS '更新时间';
-- Name: COLUMN sys_role_permissions.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.deleted_at IS '删除时间';
-- Name: COLUMN sys_role_permissions.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.created_by IS '创建者ID';
-- Name: COLUMN sys_role_permissions.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.updated_by IS '更新者ID';
-- Name: COLUMN sys_role_permissions.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.deleted_by IS '删除者ID';
-- Name: COLUMN sys_role_permissions.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.tenant_id IS '租户ID';
-- Name: COLUMN sys_role_permissions.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.status IS '状态';
-- Name: COLUMN sys_role_permissions.role_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.role_id IS 'API资源ID（关联sys_apis.id）';
-- Name: COLUMN sys_role_permissions.permission_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.permission_id IS '权限ID（关联sys_permissions.id）';
-- Name: COLUMN sys_role_permissions.effect; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.effect IS '生效方式';
-- Name: COLUMN sys_role_permissions.priority; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_role_permissions.priority IS '优先级（-100~100，值越大优先级越高）';
-- Name: sys_role_permissions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_role_permissions" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_role_permissions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_roles; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_roles" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "remark" character varying,
  "description" character varying,
  "sort_order" bigint DEFAULT 0,
  "tenant_id" bigint DEFAULT 0,
  "status" character varying DEFAULT 'ON'::character varying NOT NULL,
  "name" character varying,
  "code" character varying,
  "is_protected" boolean DEFAULT false NOT NULL,
  "type" character varying DEFAULT 'TENANT'::character varying NOT NULL,
  "parent_id" bigint
);
-- Name: TABLE sys_roles; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_roles IS '角色表';
-- Name: COLUMN sys_roles.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.id IS 'id';
-- Name: COLUMN sys_roles.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.created_at IS '创建时间';
-- Name: COLUMN sys_roles.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.updated_at IS '更新时间';
-- Name: COLUMN sys_roles.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.deleted_at IS '删除时间';
-- Name: COLUMN sys_roles.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.created_by IS '创建者ID';
-- Name: COLUMN sys_roles.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.updated_by IS '更新者ID';
-- Name: COLUMN sys_roles.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.deleted_by IS '删除者ID';
-- Name: COLUMN sys_roles.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.remark IS '备注';
-- Name: COLUMN sys_roles.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.description IS '描述';
-- Name: COLUMN sys_roles.sort_order; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.sort_order IS '排序值（越小越靠前）';
-- Name: COLUMN sys_roles.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.tenant_id IS '租户ID';
-- Name: COLUMN sys_roles.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.status IS '状态';
-- Name: COLUMN sys_roles.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.name IS '角色名称';
-- Name: COLUMN sys_roles.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.code IS '角色标识';
-- Name: COLUMN sys_roles.is_protected; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.is_protected IS '是否受保护的角色';
-- Name: COLUMN sys_roles.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.type IS '角色类型';
-- Name: COLUMN sys_roles.parent_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_roles.parent_id IS '父角色ID，0表示无父级';
-- Name: sys_roles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_roles" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_roles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_scim_external_ids; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_scim_external_ids" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "resource_type" character varying NOT NULL,
  "resource_id" bigint NOT NULL,
  "external_id" character varying NOT NULL
);
-- Name: TABLE sys_scim_external_ids; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_scim_external_ids IS 'SCIM 外部标识映射表';
-- Name: COLUMN sys_scim_external_ids.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.id IS 'id';
-- Name: COLUMN sys_scim_external_ids.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.created_at IS '创建时间';
-- Name: COLUMN sys_scim_external_ids.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.updated_at IS '更新时间';
-- Name: COLUMN sys_scim_external_ids.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.deleted_at IS '删除时间';
-- Name: COLUMN sys_scim_external_ids.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.tenant_id IS '租户ID';
-- Name: COLUMN sys_scim_external_ids.resource_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.resource_type IS '资源类型：user / group';
-- Name: COLUMN sys_scim_external_ids.resource_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.resource_id IS '平台资源 ID（user -> sys_users.id，group -> sys_org_units.id）';
-- Name: COLUMN sys_scim_external_ids.external_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_external_ids.external_id IS '外部系统内的唯一标识（SCIM externalId）';
-- Name: sys_scim_external_ids_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_scim_external_ids" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_scim_external_ids_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_scim_provision_targets; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_scim_provision_targets" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "name" character varying NOT NULL,
  "base_url" character varying NOT NULL,
  "token" character varying,
  "enabled" boolean DEFAULT true NOT NULL,
  "last_synced_at" timestamp with time zone,
  "last_error" character varying,
  "org_unit_id" bigint DEFAULT 0 NOT NULL
);
-- Name: TABLE sys_scim_provision_targets; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_scim_provision_targets IS 'SCIM 出向推送目标表';
-- Name: COLUMN sys_scim_provision_targets.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.id IS 'id';
-- Name: COLUMN sys_scim_provision_targets.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.created_at IS '创建时间';
-- Name: COLUMN sys_scim_provision_targets.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.updated_at IS '更新时间';
-- Name: COLUMN sys_scim_provision_targets.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.deleted_at IS '删除时间';
-- Name: COLUMN sys_scim_provision_targets.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.tenant_id IS '租户ID';
-- Name: COLUMN sys_scim_provision_targets.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.name IS '目标名称（如 crm-prod）';
-- Name: COLUMN sys_scim_provision_targets.base_url; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.base_url IS '下游 SCIM 2.0 根地址（如 https://crm.example.com/scim/v2）';
-- Name: COLUMN sys_scim_provision_targets.token; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.token IS '下游 SCIM Bearer Token（密文存储）';
-- Name: COLUMN sys_scim_provision_targets.enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.enabled IS '是否启用';
-- Name: COLUMN sys_scim_provision_targets.last_synced_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.last_synced_at IS '最近一次成功推送时间';
-- Name: COLUMN sys_scim_provision_targets.last_error; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.last_error IS '最近一次推送错误信息';
-- Name: COLUMN sys_scim_provision_targets.org_unit_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_provision_targets.org_unit_id IS '推送范围：仅该组织单元下的用户（0=全租户）';
-- Name: sys_scim_provision_targets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_scim_provision_targets" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_scim_provision_targets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_scim_tokens; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_scim_tokens" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "name" character varying NOT NULL,
  "token_hash" character varying NOT NULL,
  "token_prefix" character varying,
  "enabled" boolean DEFAULT true NOT NULL,
  "last_used_at" timestamp with time zone,
  "expires_at" timestamp with time zone
);
-- Name: TABLE sys_scim_tokens; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_scim_tokens IS 'SCIM 目录同步访问令牌表';
-- Name: COLUMN sys_scim_tokens.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.id IS 'id';
-- Name: COLUMN sys_scim_tokens.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.created_at IS '创建时间';
-- Name: COLUMN sys_scim_tokens.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.updated_at IS '更新时间';
-- Name: COLUMN sys_scim_tokens.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.deleted_at IS '删除时间';
-- Name: COLUMN sys_scim_tokens.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.tenant_id IS '租户ID';
-- Name: COLUMN sys_scim_tokens.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.name IS '客户端名称（如 okta-prod / azure-ad）';
-- Name: COLUMN sys_scim_tokens.token_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.token_hash IS '令牌哈希（sha256 十六进制，明文仅创建时返回一次）';
-- Name: COLUMN sys_scim_tokens.token_prefix; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.token_prefix IS '令牌前缀（仅展示与辨识用，如 scim_ab12）';
-- Name: COLUMN sys_scim_tokens.enabled; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.enabled IS '是否启用';
-- Name: COLUMN sys_scim_tokens.last_used_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.last_used_at IS '最近一次使用时间';
-- Name: COLUMN sys_scim_tokens.expires_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_scim_tokens.expires_at IS '过期时间；为空表示不过期';
-- Name: sys_scim_tokens_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_scim_tokens" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_scim_tokens_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_tasks; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_tasks" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "remark" character varying,
  "tenant_id" bigint DEFAULT 0,
  "type" character varying DEFAULT 'PERIODIC'::character varying,
  "type_name" character varying,
  "task_payload" jsonb,
  "cron_spec" character varying,
  "task_options" jsonb,
  "enable" boolean DEFAULT false
);
-- Name: TABLE sys_tasks; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_tasks IS '任务表';
-- Name: COLUMN sys_tasks.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.id IS 'id';
-- Name: COLUMN sys_tasks.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.created_at IS '创建时间';
-- Name: COLUMN sys_tasks.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.updated_at IS '更新时间';
-- Name: COLUMN sys_tasks.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.deleted_at IS '删除时间';
-- Name: COLUMN sys_tasks.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.created_by IS '创建者ID';
-- Name: COLUMN sys_tasks.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.updated_by IS '更新者ID';
-- Name: COLUMN sys_tasks.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.deleted_by IS '删除者ID';
-- Name: COLUMN sys_tasks.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.remark IS '备注';
-- Name: COLUMN sys_tasks.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.tenant_id IS '租户ID';
-- Name: COLUMN sys_tasks.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.type IS '任务类型';
-- Name: COLUMN sys_tasks.type_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.type_name IS '任务执行类型名';
-- Name: COLUMN sys_tasks.task_payload; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.task_payload IS '任务数据';
-- Name: COLUMN sys_tasks.cron_spec; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.cron_spec IS 'cron表达式';
-- Name: COLUMN sys_tasks.task_options; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.task_options IS '任务选项';
-- Name: COLUMN sys_tasks.enable; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tasks.enable IS '启用/禁用任务';
-- Name: sys_tasks_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_tasks" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_tasks_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_tenants; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_tenants" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "remark" character varying,
  "name" character varying,
  "code" character varying,
  "logo_url" character varying,
  "domain" character varying,
  "industry" character varying,
  "admin_user_id" bigint,
  "status" character varying DEFAULT 'ON'::character varying,
  "type" character varying DEFAULT 'PAID'::character varying,
  "audit_status" character varying,
  "subscription_at" timestamp with time zone,
  "unsubscribe_at" timestamp with time zone,
  "subscription_plan" character varying,
  "expired_at" timestamp with time zone,
  "brand_display_name" character varying,
  "brand_primary_color" character varying,
  "brand_login_domain" character varying,
  "auth_flow_json" character varying
);
-- Name: TABLE sys_tenants; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_tenants IS '租户表';
-- Name: COLUMN sys_tenants.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.id IS 'id';
-- Name: COLUMN sys_tenants.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.created_at IS '创建时间';
-- Name: COLUMN sys_tenants.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.updated_at IS '更新时间';
-- Name: COLUMN sys_tenants.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.deleted_at IS '删除时间';
-- Name: COLUMN sys_tenants.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.created_by IS '创建者ID';
-- Name: COLUMN sys_tenants.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.updated_by IS '更新者ID';
-- Name: COLUMN sys_tenants.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.deleted_by IS '删除者ID';
-- Name: COLUMN sys_tenants.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.remark IS '备注';
-- Name: COLUMN sys_tenants.name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.name IS '租户名称';
-- Name: COLUMN sys_tenants.code; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.code IS '租户编号';
-- Name: COLUMN sys_tenants.logo_url; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.logo_url IS '租户logo地址';
-- Name: COLUMN sys_tenants.domain; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.domain IS '租户专属域名';
-- Name: COLUMN sys_tenants.industry; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.industry IS '所属行业';
-- Name: COLUMN sys_tenants.admin_user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.admin_user_id IS '管理员用户ID';
-- Name: COLUMN sys_tenants.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.status IS '租户状态';
-- Name: COLUMN sys_tenants.type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.type IS '租户类型';
-- Name: COLUMN sys_tenants.audit_status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.audit_status IS '审核状态';
-- Name: COLUMN sys_tenants.subscription_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.subscription_at IS '订阅时间';
-- Name: COLUMN sys_tenants.unsubscribe_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.unsubscribe_at IS '取消订阅时间';
-- Name: COLUMN sys_tenants.subscription_plan; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.subscription_plan IS '订阅套餐';
-- Name: COLUMN sys_tenants.expired_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.expired_at IS '租户有效期';
-- Name: COLUMN sys_tenants.brand_display_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.brand_display_name IS '登录页展示名（白标，空则回退租户名称）';
-- Name: COLUMN sys_tenants.brand_primary_color; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.brand_primary_color IS '登录页主色（白标，如 #1677ff，空则默认主题）';
-- Name: COLUMN sys_tenants.brand_login_domain; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.brand_login_domain IS '独立登录域名（白标，空则共用部署域名）';
-- Name: COLUMN sys_tenants.auth_flow_json; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_tenants.auth_flow_json IS '认证流编排配置 JSON：captcha/risk/mfa 三键，取值 inherit|on|off、inherit|on|observe|off、inherit|enforce；缺省键 inherit=沿用全局策略';
-- Name: sys_tenants_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_tenants" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_tenants_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_backup_codes; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_backup_codes" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "code_hash" character varying NOT NULL,
  "batch_id" character varying NOT NULL,
  "used_at" timestamp with time zone
);
-- Name: TABLE sys_user_backup_codes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_backup_codes IS '用户 MFA 备份码表';
-- Name: COLUMN sys_user_backup_codes.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.id IS 'id';
-- Name: COLUMN sys_user_backup_codes.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.created_at IS '创建时间';
-- Name: COLUMN sys_user_backup_codes.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.updated_at IS '更新时间';
-- Name: COLUMN sys_user_backup_codes.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_backup_codes.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_backup_codes.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.user_id IS '关联主表的用户ID';
-- Name: COLUMN sys_user_backup_codes.code_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.code_hash IS '备份码 HMAC 摘要（十六进制）';
-- Name: COLUMN sys_user_backup_codes.batch_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.batch_id IS '生成批次号，重新生成时作废旧批';
-- Name: COLUMN sys_user_backup_codes.used_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_backup_codes.used_at IS '被使用的时间；为空表示未使用';
-- Name: sys_user_backup_codes_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_backup_codes" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_backup_codes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_credentials; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_credentials" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "identity_type" character varying DEFAULT 'USERNAME'::character varying,
  "identifier" character varying,
  "credential_type" character varying DEFAULT 'PASSWORD_HASH'::character varying,
  "credential" character varying,
  "is_primary" boolean DEFAULT false,
  "status" character varying DEFAULT 'ENABLED'::character varying,
  "extra_info" jsonb,
  "provider" character varying,
  "provider_account_id" character varying,
  "activate_token_hash" character varying,
  "activate_token_expires_at" timestamp with time zone,
  "activate_token_used_at" timestamp with time zone,
  "reset_token_hash" character varying,
  "reset_token_expires_at" timestamp with time zone,
  "reset_token_used_at" timestamp with time zone
);
-- Name: TABLE sys_user_credentials; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_credentials IS '用户认证信息表';
-- Name: COLUMN sys_user_credentials.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.id IS 'id';
-- Name: COLUMN sys_user_credentials.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.created_at IS '创建时间';
-- Name: COLUMN sys_user_credentials.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.updated_at IS '更新时间';
-- Name: COLUMN sys_user_credentials.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_credentials.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_credentials.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.user_id IS '关联主表的用户ID';
-- Name: COLUMN sys_user_credentials.identity_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.identity_type IS '认证方式类型';
-- Name: COLUMN sys_user_credentials.identifier; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.identifier IS '身份唯一标识符';
-- Name: COLUMN sys_user_credentials.credential_type; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.credential_type IS '凭证类型';
-- Name: COLUMN sys_user_credentials.credential; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.credential IS '凭证';
-- Name: COLUMN sys_user_credentials.is_primary; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.is_primary IS '是否主认证方式';
-- Name: COLUMN sys_user_credentials.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.status IS '凭证状态';
-- Name: COLUMN sys_user_credentials.extra_info; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.extra_info IS '扩展信息';
-- Name: COLUMN sys_user_credentials.provider; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.provider IS '第三方平台标识';
-- Name: COLUMN sys_user_credentials.provider_account_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.provider_account_id IS '第三方平台的账号唯一ID';
-- Name: COLUMN sys_user_credentials.activate_token_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.activate_token_hash IS '激活令牌哈希（不要存明文）';
-- Name: COLUMN sys_user_credentials.activate_token_expires_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.activate_token_expires_at IS '激活令牌到期时间';
-- Name: COLUMN sys_user_credentials.activate_token_used_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.activate_token_used_at IS '激活令牌使用时间，单次使用时记录';
-- Name: COLUMN sys_user_credentials.reset_token_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.reset_token_hash IS '重置密码令牌哈希（不要存明文）';
-- Name: COLUMN sys_user_credentials.reset_token_expires_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.reset_token_expires_at IS '重置令牌到期时间';
-- Name: COLUMN sys_user_credentials.reset_token_used_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_credentials.reset_token_used_at IS '重置令牌使用时间';
-- Name: sys_user_credentials_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_credentials" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_credentials_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_identities; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_identities" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint NOT NULL,
  "provider_id" bigint NOT NULL,
  "external_id" character varying NOT NULL,
  "email" character varying,
  "username" character varying,
  "display_name" character varying,
  "avatar" character varying,
  "raw_claims" character varying,
  "linked_at" timestamp with time zone,
  "last_login_at" timestamp with time zone
);
-- Name: TABLE sys_user_identities; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_identities IS '用户外部身份绑定表（账号链接）';
-- Name: COLUMN sys_user_identities.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.id IS 'id';
-- Name: COLUMN sys_user_identities.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.created_at IS '创建时间';
-- Name: COLUMN sys_user_identities.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.updated_at IS '更新时间';
-- Name: COLUMN sys_user_identities.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_identities.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_identities.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.user_id IS '关联平台用户 ID';
-- Name: COLUMN sys_user_identities.provider_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.provider_id IS '关联身份源 ID';
-- Name: COLUMN sys_user_identities.external_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.external_id IS '外部身份在 IdP 内的唯一标识（OIDC sub / SAML NameID）';
-- Name: COLUMN sys_user_identities.email; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.email IS '外部身份邮箱（仅展示与自动匹配用）';
-- Name: COLUMN sys_user_identities.username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.username IS '外部身份用户名（仅展示用）';
-- Name: COLUMN sys_user_identities.display_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.display_name IS '外部身份显示名（仅展示用）';
-- Name: COLUMN sys_user_identities.avatar; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.avatar IS '外部身份头像地址';
-- Name: COLUMN sys_user_identities.raw_claims; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.raw_claims IS '首次/最近登录时的原始属性快照（JSON）';
-- Name: COLUMN sys_user_identities.linked_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.linked_at IS '绑定时间';
-- Name: COLUMN sys_user_identities.last_login_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_identities.last_login_at IS '最近一次通过该身份登录的时间';
-- Name: sys_user_identities_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_identities" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_identities_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_mfa_factors; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_mfa_factors" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "method" character varying DEFAULT 'TOTP'::character varying,
  "secret_hash" character varying,
  "display_name" character varying,
  "status" character varying DEFAULT 'ENABLED'::character varying,
  "last_used_at" timestamp with time zone
);
-- Name: TABLE sys_user_mfa_factors; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_mfa_factors IS '用户 MFA 因子表';
-- Name: COLUMN sys_user_mfa_factors.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.id IS 'id';
-- Name: COLUMN sys_user_mfa_factors.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.created_at IS '创建时间';
-- Name: COLUMN sys_user_mfa_factors.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.updated_at IS '更新时间';
-- Name: COLUMN sys_user_mfa_factors.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_mfa_factors.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_mfa_factors.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.user_id IS '关联主表的用户ID';
-- Name: COLUMN sys_user_mfa_factors.method; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.method IS 'MFA 方法';
-- Name: COLUMN sys_user_mfa_factors.secret_hash; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.secret_hash IS 'MFA secret 密文（AES-GCM 加密，base64 编码；TOTP 校验需还原明文）';
-- Name: COLUMN sys_user_mfa_factors.display_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.display_name IS '设备/因子展示名（用户自定义）';
-- Name: COLUMN sys_user_mfa_factors.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.status IS '因子状态';
-- Name: COLUMN sys_user_mfa_factors.last_used_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_mfa_factors.last_used_at IS '最近一次用于验证的时间';
-- Name: sys_user_mfa_factors_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_mfa_factors" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_mfa_factors_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_org_units; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_org_units" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint DEFAULT 0,
  "remark" character varying,
  "user_id" bigint NOT NULL,
  "org_unit_id" bigint NOT NULL,
  "position_id" bigint,
  "start_at" timestamp with time zone,
  "end_at" timestamp with time zone,
  "assigned_at" timestamp with time zone,
  "assigned_by" bigint,
  "is_primary" boolean DEFAULT false NOT NULL,
  "status" character varying DEFAULT 'ACTIVE'::character varying
);
-- Name: TABLE sys_user_org_units; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_org_units IS '成员与组织单元关联表';
-- Name: COLUMN sys_user_org_units.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.id IS 'id';
-- Name: COLUMN sys_user_org_units.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.created_at IS '创建时间';
-- Name: COLUMN sys_user_org_units.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.updated_at IS '更新时间';
-- Name: COLUMN sys_user_org_units.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_org_units.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.created_by IS '创建者ID';
-- Name: COLUMN sys_user_org_units.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.updated_by IS '更新者ID';
-- Name: COLUMN sys_user_org_units.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.deleted_by IS '删除者ID';
-- Name: COLUMN sys_user_org_units.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_org_units.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.remark IS '备注';
-- Name: COLUMN sys_user_org_units.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.user_id IS '用户ID';
-- Name: COLUMN sys_user_org_units.org_unit_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.org_unit_id IS '组织单元 ID';
-- Name: COLUMN sys_user_org_units.position_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.position_id IS '岗位 ID（可选，冗余）';
-- Name: COLUMN sys_user_org_units.start_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.start_at IS '生效时间（UTC）';
-- Name: COLUMN sys_user_org_units.end_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.end_at IS '结束时间（UTC）';
-- Name: COLUMN sys_user_org_units.assigned_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.assigned_at IS '分配时间（UTC）';
-- Name: COLUMN sys_user_org_units.assigned_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.assigned_by IS '分配者用户 ID';
-- Name: COLUMN sys_user_org_units.is_primary; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.is_primary IS '是否为主所属';
-- Name: COLUMN sys_user_org_units.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_org_units.status IS '关联状态';
-- Name: sys_user_org_units_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_org_units" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_org_units_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_positions; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_positions" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint DEFAULT 0,
  "remark" character varying,
  "user_id" bigint NOT NULL,
  "position_id" bigint NOT NULL,
  "is_primary" boolean DEFAULT false,
  "start_at" timestamp with time zone,
  "end_at" timestamp with time zone,
  "assigned_at" timestamp with time zone,
  "assigned_by" bigint,
  "status" character varying DEFAULT 'ACTIVE'::character varying NOT NULL
);
-- Name: TABLE sys_user_positions; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_positions IS '用户与岗位关联表';
-- Name: COLUMN sys_user_positions.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.id IS 'id';
-- Name: COLUMN sys_user_positions.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.created_at IS '创建时间';
-- Name: COLUMN sys_user_positions.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.updated_at IS '更新时间';
-- Name: COLUMN sys_user_positions.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_positions.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.created_by IS '创建者ID';
-- Name: COLUMN sys_user_positions.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.updated_by IS '更新者ID';
-- Name: COLUMN sys_user_positions.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.deleted_by IS '删除者ID';
-- Name: COLUMN sys_user_positions.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_positions.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.remark IS '备注';
-- Name: COLUMN sys_user_positions.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.user_id IS '用户ID';
-- Name: COLUMN sys_user_positions.position_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.position_id IS '岗位ID';
-- Name: COLUMN sys_user_positions.is_primary; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.is_primary IS '是否主岗位';
-- Name: COLUMN sys_user_positions.start_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.start_at IS '生效时间';
-- Name: COLUMN sys_user_positions.end_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.end_at IS '失效时间';
-- Name: COLUMN sys_user_positions.assigned_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.assigned_at IS '岗位分配时间';
-- Name: COLUMN sys_user_positions.assigned_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.assigned_by IS '分配者用户 ID';
-- Name: COLUMN sys_user_positions.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_positions.status IS '岗位状态';
-- Name: sys_user_positions_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_positions" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_positions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_roles; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_roles" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint NOT NULL,
  "role_id" bigint NOT NULL,
  "start_at" timestamp with time zone,
  "end_at" timestamp with time zone,
  "assigned_at" timestamp with time zone,
  "assigned_by" bigint,
  "is_primary" boolean DEFAULT false NOT NULL,
  "status" character varying DEFAULT 'ACTIVE'::character varying NOT NULL,
  "source" character varying DEFAULT 'MANUAL'::character varying NOT NULL
);
-- Name: TABLE sys_user_roles; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_roles IS '用户与角色关联表';
-- Name: COLUMN sys_user_roles.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.id IS 'id';
-- Name: COLUMN sys_user_roles.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.created_at IS '创建时间';
-- Name: COLUMN sys_user_roles.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.updated_at IS '更新时间';
-- Name: COLUMN sys_user_roles.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_roles.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.created_by IS '创建者ID';
-- Name: COLUMN sys_user_roles.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.updated_by IS '更新者ID';
-- Name: COLUMN sys_user_roles.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.deleted_by IS '删除者ID';
-- Name: COLUMN sys_user_roles.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_roles.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.user_id IS '用户ID';
-- Name: COLUMN sys_user_roles.role_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.role_id IS '角色ID';
-- Name: COLUMN sys_user_roles.start_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.start_at IS '生效时间（UTC）';
-- Name: COLUMN sys_user_roles.end_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.end_at IS '失效时间（UTC）';
-- Name: COLUMN sys_user_roles.assigned_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.assigned_at IS '分配时间（UTC）';
-- Name: COLUMN sys_user_roles.assigned_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.assigned_by IS '分配者用户ID';
-- Name: COLUMN sys_user_roles.is_primary; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.is_primary IS '是否为主角色';
-- Name: COLUMN sys_user_roles.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.status IS '岗位状态';
-- Name: COLUMN sys_user_roles.source; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_roles.source IS '绑定来源';
-- Name: sys_user_roles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_roles" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_roles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_user_webauthn_credentials; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_user_webauthn_credentials" (
  "id" bigint NOT NULL,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "tenant_id" bigint DEFAULT 0,
  "user_id" bigint,
  "credential_id" character varying NOT NULL,
  "public_key" bytea NOT NULL,
  "sign_count" bigint DEFAULT 0 NOT NULL,
  "transports" jsonb,
  "aaguid" character varying,
  "backup_eligible" boolean DEFAULT false NOT NULL,
  "backup_state" boolean DEFAULT false NOT NULL,
  "display_name" character varying,
  "last_used_at" timestamp with time zone
);
-- Name: TABLE sys_user_webauthn_credentials; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_user_webauthn_credentials IS '用户 WebAuthn/Passkey 凭据表';
-- Name: COLUMN sys_user_webauthn_credentials.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.id IS 'id';
-- Name: COLUMN sys_user_webauthn_credentials.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.created_at IS '创建时间';
-- Name: COLUMN sys_user_webauthn_credentials.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.updated_at IS '更新时间';
-- Name: COLUMN sys_user_webauthn_credentials.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.deleted_at IS '删除时间';
-- Name: COLUMN sys_user_webauthn_credentials.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.tenant_id IS '租户ID';
-- Name: COLUMN sys_user_webauthn_credentials.user_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.user_id IS '关联主表的用户ID';
-- Name: COLUMN sys_user_webauthn_credentials.credential_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.credential_id IS '认证器生成的凭据 ID（base64url 无填充）';
-- Name: COLUMN sys_user_webauthn_credentials.public_key; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.public_key IS 'COSE 公钥（验签用）';
-- Name: COLUMN sys_user_webauthn_credentials.sign_count; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.sign_count IS '签名计数器（防克隆检测）';
-- Name: COLUMN sys_user_webauthn_credentials.transports; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.transports IS '传输方式（usb/nfc/ble/internal/hybrid）';
-- Name: COLUMN sys_user_webauthn_credentials.aaguid; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.aaguid IS '认证器型号标识 AAGUID';
-- Name: COLUMN sys_user_webauthn_credentials.backup_eligible; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.backup_eligible IS '凭据是否可被备份（同步到其它设备）';
-- Name: COLUMN sys_user_webauthn_credentials.backup_state; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.backup_state IS '凭据当前是否处于已备份状态';
-- Name: COLUMN sys_user_webauthn_credentials.display_name; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.display_name IS '设备/凭据展示名（用户自定义）';
-- Name: COLUMN sys_user_webauthn_credentials.last_used_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_user_webauthn_credentials.last_used_at IS '最近一次用于验证的时间';
-- Name: sys_user_webauthn_credentials_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_user_webauthn_credentials" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_user_webauthn_credentials_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: sys_users; Type: TABLE; Schema: public; Owner: -
CREATE TABLE IF NOT EXISTS "sys_users" (
  "id" bigint NOT NULL,
  "created_by" bigint,
  "updated_by" bigint,
  "deleted_by" bigint,
  "created_at" timestamp with time zone,
  "updated_at" timestamp with time zone,
  "deleted_at" timestamp with time zone,
  "remark" character varying,
  "tenant_id" bigint DEFAULT 0,
  "username" character varying,
  "nickname" character varying,
  "realname" character varying,
  "email" character varying,
  "mobile" character varying DEFAULT ''::character varying,
  "telephone" character varying DEFAULT ''::character varying,
  "avatar" character varying,
  "address" character varying DEFAULT ''::character varying,
  "region" character varying DEFAULT ''::character varying,
  "description" character varying,
  "gender" character varying DEFAULT 'SECRET'::character varying,
  "last_login_at" timestamp with time zone,
  "last_login_ip" character varying,
  "locked_until" timestamp with time zone,
  "status" character varying DEFAULT 'NORMAL'::character varying,
  "extra_attributes" text,
  "must_change_password" boolean DEFAULT false NOT NULL
);
-- Name: TABLE sys_users; Type: COMMENT; Schema: public; Owner: -
COMMENT ON TABLE sys_users IS '用户表';
-- Name: COLUMN sys_users.id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.id IS 'id';
-- Name: COLUMN sys_users.created_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.created_by IS '创建者ID';
-- Name: COLUMN sys_users.updated_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.updated_by IS '更新者ID';
-- Name: COLUMN sys_users.deleted_by; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.deleted_by IS '删除者ID';
-- Name: COLUMN sys_users.created_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.created_at IS '创建时间';
-- Name: COLUMN sys_users.updated_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.updated_at IS '更新时间';
-- Name: COLUMN sys_users.deleted_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.deleted_at IS '删除时间';
-- Name: COLUMN sys_users.remark; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.remark IS '备注';
-- Name: COLUMN sys_users.tenant_id; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.tenant_id IS '租户ID';
-- Name: COLUMN sys_users.username; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.username IS '用户名';
-- Name: COLUMN sys_users.nickname; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.nickname IS '昵称';
-- Name: COLUMN sys_users.realname; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.realname IS '真实名字';
-- Name: COLUMN sys_users.email; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.email IS '电子邮箱';
-- Name: COLUMN sys_users.mobile; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.mobile IS '手机号码';
-- Name: COLUMN sys_users.telephone; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.telephone IS '座机号码';
-- Name: COLUMN sys_users.avatar; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.avatar IS '头像';
-- Name: COLUMN sys_users.address; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.address IS '地址';
-- Name: COLUMN sys_users.region; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.region IS '国家地区';
-- Name: COLUMN sys_users.description; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.description IS '个人说明';
-- Name: COLUMN sys_users.gender; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.gender IS '性别';
-- Name: COLUMN sys_users.last_login_at; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.last_login_at IS '最后一次登录的时间';
-- Name: COLUMN sys_users.last_login_ip; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.last_login_ip IS '最后一次登录的IP';
-- Name: COLUMN sys_users.locked_until; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.locked_until IS '锁定截止时间';
-- Name: COLUMN sys_users.status; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.status IS '状态';
-- Name: COLUMN sys_users.extra_attributes; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.extra_attributes IS '用户自定义属性(JSON object 文本;管理台+API 可读写)';
-- Name: COLUMN sys_users.must_change_password; Type: COMMENT; Schema: public; Owner: -
COMMENT ON COLUMN sys_users.must_change_password IS '强制改密标志(管理员重置/初始密码后置 true,本人改密清除)';
-- Name: sys_users_id_seq; Type: SEQUENCE; Schema: public; Owner: -
ALTER TABLE "sys_users" ALTER COLUMN id ADD GENERATED BY DEFAULT AS IDENTITY (
    SEQUENCE NAME public.sys_users_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1
);
-- Name: iam_applications iam_applications_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "iam_applications"
    ADD CONSTRAINT iam_applications_pkey PRIMARY KEY (id);
-- Name: iam_authorization_codes iam_authorization_codes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "iam_authorization_codes"
    ADD CONSTRAINT iam_authorization_codes_pkey PRIMARY KEY (id);
-- Name: internal_message_categories internal_message_categories_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "internal_message_categories"
    ADD CONSTRAINT internal_message_categories_pkey PRIMARY KEY (id);
-- Name: internal_message_recipients internal_message_recipients_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "internal_message_recipients"
    ADD CONSTRAINT internal_message_recipients_pkey PRIMARY KEY (id);
-- Name: internal_messages internal_messages_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "internal_messages"
    ADD CONSTRAINT internal_messages_pkey PRIMARY KEY (id);
-- Name: notification_preferences notification_preferences_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "notification_preferences"
    ADD CONSTRAINT notification_preferences_pkey PRIMARY KEY (id);
-- Name: notification_templates notification_templates_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "notification_templates"
    ADD CONSTRAINT notification_templates_pkey PRIMARY KEY (id);
-- Name: sys_api_audit_logs sys_api_audit_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_api_audit_logs"
    ADD CONSTRAINT sys_api_audit_logs_pkey PRIMARY KEY (id);
-- Name: sys_api_tokens sys_api_tokens_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_api_tokens"
    ADD CONSTRAINT sys_api_tokens_pkey PRIMARY KEY (id);
-- Name: sys_apis sys_apis_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_apis"
    ADD CONSTRAINT sys_apis_pkey PRIMARY KEY (id);
-- Name: sys_data_access_audit_logs sys_data_access_audit_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_data_access_audit_logs"
    ADD CONSTRAINT sys_data_access_audit_logs_pkey PRIMARY KEY (id);
-- Name: sys_dict_entries sys_dict_entries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_dict_entries"
    ADD CONSTRAINT sys_dict_entries_pkey PRIMARY KEY (id);
-- Name: sys_dict_entry_i18n sys_dict_entry_i18n_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_dict_entry_i18n"
    ADD CONSTRAINT sys_dict_entry_i18n_pkey PRIMARY KEY (id);
-- Name: sys_dict_types sys_dict_types_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_dict_types"
    ADD CONSTRAINT sys_dict_types_pkey PRIMARY KEY (id);
-- Name: sys_dynamic_groups sys_dynamic_groups_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_dynamic_groups"
    ADD CONSTRAINT sys_dynamic_groups_pkey PRIMARY KEY (id);
-- Name: sys_hook_deliveries sys_hook_deliveries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_hook_deliveries"
    ADD CONSTRAINT sys_hook_deliveries_pkey PRIMARY KEY (id);
-- Name: sys_identity_providers sys_identity_providers_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_identity_providers"
    ADD CONSTRAINT sys_identity_providers_pkey PRIMARY KEY (id);
-- Name: sys_languages sys_languages_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_languages"
    ADD CONSTRAINT sys_languages_pkey PRIMARY KEY (id);
-- Name: sys_login_audit_logs sys_login_audit_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_login_audit_logs"
    ADD CONSTRAINT sys_login_audit_logs_pkey PRIMARY KEY (id);
-- Name: sys_login_policies sys_login_policies_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_login_policies"
    ADD CONSTRAINT sys_login_policies_pkey PRIMARY KEY (id);
-- Name: sys_menus sys_menus_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_menus"
    ADD CONSTRAINT sys_menus_pkey PRIMARY KEY (id);
-- Name: sys_monitor_alert_rules sys_monitor_alert_rules_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_monitor_alert_rules"
    ADD CONSTRAINT sys_monitor_alert_rules_pkey PRIMARY KEY (id);
-- Name: sys_notification_channels sys_notification_channels_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_notification_channels"
    ADD CONSTRAINT sys_notification_channels_pkey PRIMARY KEY (id);
-- Name: sys_notification_deliveries sys_notification_deliveries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_notification_deliveries"
    ADD CONSTRAINT sys_notification_deliveries_pkey PRIMARY KEY (id);
-- Name: sys_notification_rules sys_notification_rules_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_notification_rules"
    ADD CONSTRAINT sys_notification_rules_pkey PRIMARY KEY (id);
-- Name: sys_oauth_consents sys_oauth_consents_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_oauth_consents"
    ADD CONSTRAINT sys_oauth_consents_pkey PRIMARY KEY (id);
-- Name: sys_operation_audit_logs sys_operation_audit_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_operation_audit_logs"
    ADD CONSTRAINT sys_operation_audit_logs_pkey PRIMARY KEY (id);
-- Name: sys_org_units sys_org_units_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_org_units"
    ADD CONSTRAINT sys_org_units_pkey PRIMARY KEY (id);
-- Name: sys_permission_apis sys_permission_apis_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_permission_apis"
    ADD CONSTRAINT sys_permission_apis_pkey PRIMARY KEY (id);
-- Name: sys_permission_audit_logs sys_permission_audit_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_permission_audit_logs"
    ADD CONSTRAINT sys_permission_audit_logs_pkey PRIMARY KEY (id);
-- Name: sys_permission_groups sys_permission_groups_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_permission_groups"
    ADD CONSTRAINT sys_permission_groups_pkey PRIMARY KEY (id);
-- Name: sys_permission_menus sys_permission_menus_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_permission_menus"
    ADD CONSTRAINT sys_permission_menus_pkey PRIMARY KEY (id);
-- Name: sys_permission_policies sys_permission_policies_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_permission_policies"
    ADD CONSTRAINT sys_permission_policies_pkey PRIMARY KEY (id);
-- Name: sys_permissions sys_permissions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_permissions"
    ADD CONSTRAINT sys_permissions_pkey PRIMARY KEY (id);
-- Name: sys_policy_evaluation_logs sys_policy_evaluation_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_policy_evaluation_logs"
    ADD CONSTRAINT sys_policy_evaluation_logs_pkey PRIMARY KEY (id);
-- Name: sys_positions sys_positions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_positions"
    ADD CONSTRAINT sys_positions_pkey PRIMARY KEY (id);
-- Name: sys_privilege_elevations sys_privilege_elevations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_privilege_elevations"
    ADD CONSTRAINT sys_privilege_elevations_pkey PRIMARY KEY (id);
-- Name: sys_relation_tuples sys_relation_tuples_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_relation_tuples"
    ADD CONSTRAINT sys_relation_tuples_pkey PRIMARY KEY (id);
-- Name: sys_risk_events sys_risk_events_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_risk_events"
    ADD CONSTRAINT sys_risk_events_pkey PRIMARY KEY (id);
-- Name: sys_role_metadata sys_role_metadata_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_role_metadata"
    ADD CONSTRAINT sys_role_metadata_pkey PRIMARY KEY (id);
-- Name: sys_role_permissions sys_role_permissions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_role_permissions"
    ADD CONSTRAINT sys_role_permissions_pkey PRIMARY KEY (id);
-- Name: sys_roles sys_roles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_roles"
    ADD CONSTRAINT sys_roles_pkey PRIMARY KEY (id);
-- Name: sys_scim_external_ids sys_scim_external_ids_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_scim_external_ids"
    ADD CONSTRAINT sys_scim_external_ids_pkey PRIMARY KEY (id);
-- Name: sys_scim_provision_targets sys_scim_provision_targets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_scim_provision_targets"
    ADD CONSTRAINT sys_scim_provision_targets_pkey PRIMARY KEY (id);
-- Name: sys_scim_tokens sys_scim_tokens_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_scim_tokens"
    ADD CONSTRAINT sys_scim_tokens_pkey PRIMARY KEY (id);
-- Name: sys_tasks sys_tasks_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_tasks"
    ADD CONSTRAINT sys_tasks_pkey PRIMARY KEY (id);
-- Name: sys_tenants sys_tenants_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_tenants"
    ADD CONSTRAINT sys_tenants_pkey PRIMARY KEY (id);
-- Name: sys_user_backup_codes sys_user_backup_codes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_backup_codes"
    ADD CONSTRAINT sys_user_backup_codes_pkey PRIMARY KEY (id);
-- Name: sys_user_credentials sys_user_credentials_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_credentials"
    ADD CONSTRAINT sys_user_credentials_pkey PRIMARY KEY (id);
-- Name: sys_user_identities sys_user_identities_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_identities"
    ADD CONSTRAINT sys_user_identities_pkey PRIMARY KEY (id);
-- Name: sys_user_mfa_factors sys_user_mfa_factors_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_mfa_factors"
    ADD CONSTRAINT sys_user_mfa_factors_pkey PRIMARY KEY (id);
-- Name: sys_user_org_units sys_user_org_units_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_org_units"
    ADD CONSTRAINT sys_user_org_units_pkey PRIMARY KEY (id);
-- Name: sys_user_positions sys_user_positions_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_positions"
    ADD CONSTRAINT sys_user_positions_pkey PRIMARY KEY (id);
-- Name: sys_user_roles sys_user_roles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_roles"
    ADD CONSTRAINT sys_user_roles_pkey PRIMARY KEY (id);
-- Name: sys_user_webauthn_credentials sys_user_webauthn_credentials_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_user_webauthn_credentials"
    ADD CONSTRAINT sys_user_webauthn_credentials_pkey PRIMARY KEY (id);
-- Name: sys_users sys_users_pkey; Type: CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_users"
    ADD CONSTRAINT sys_users_pkey PRIMARY KEY (id);
-- Name: dataaccessauditlog_access_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_access_type ON "sys_data_access_audit_logs" USING btree (access_type);
-- Name: dataaccessauditlog_access_type_success_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_access_type_success_created_at ON "sys_data_access_audit_logs" USING btree (access_type, success, created_at);
-- Name: dataaccessauditlog_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_created_at ON "sys_data_access_audit_logs" USING btree (created_at);
-- Name: dataaccessauditlog_data_masked; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_data_masked ON "sys_data_access_audit_logs" USING btree (data_masked);
-- Name: dataaccessauditlog_data_source_table_name_data_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_data_source_table_name_data_id ON "sys_data_access_audit_logs" USING btree (data_source, table_name, data_id);
-- Name: dataaccessauditlog_ip_address; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_ip_address ON "sys_data_access_audit_logs" USING btree (ip_address);
-- Name: dataaccessauditlog_ip_address_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_ip_address_created_at ON "sys_data_access_audit_logs" USING btree (ip_address, created_at);
-- Name: dataaccessauditlog_request_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_request_id ON "sys_data_access_audit_logs" USING btree (request_id);
-- Name: dataaccessauditlog_sql_digest; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_sql_digest ON "sys_data_access_audit_logs" USING btree (sql_digest);
-- Name: dataaccessauditlog_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_tenant_id ON "sys_data_access_audit_logs" USING btree (tenant_id);
-- Name: dataaccessauditlog_tenant_id_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_tenant_id_created_at ON "sys_data_access_audit_logs" USING btree (tenant_id, created_at);
-- Name: dataaccessauditlog_tenant_id_user_id_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_tenant_id_user_id_created_at ON "sys_data_access_audit_logs" USING btree (tenant_id, user_id, created_at);
-- Name: dataaccessauditlog_trace_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_trace_id ON "sys_data_access_audit_logs" USING btree (trace_id);
-- Name: dataaccessauditlog_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_user_id ON "sys_data_access_audit_logs" USING btree (user_id);
-- Name: dataaccessauditlog_username; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS dataaccessauditlog_username ON "sys_data_access_audit_logs" USING btree (username);
-- Name: idx_dynamic_group_role; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_dynamic_group_role ON "sys_dynamic_groups" USING btree (role_id);
-- Name: idx_dynamic_group_tenant_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_dynamic_group_tenant_code ON "sys_dynamic_groups" USING btree (tenant_id, code);
-- Name: idx_dynamic_group_tenant_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_dynamic_group_tenant_status ON "sys_dynamic_groups" USING btree (tenant_id, status);
-- Name: idx_elevation_role; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_elevation_role ON "sys_privilege_elevations" USING btree (role_id);
-- Name: idx_elevation_status_expires; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_elevation_status_expires ON "sys_privilege_elevations" USING btree (status, expires_at);
-- Name: idx_elevation_tenant_user_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_elevation_tenant_user_status ON "sys_privilege_elevations" USING btree (tenant_id, user_id, status);
-- Name: idx_hook_delivery_action_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_hook_delivery_action_created_at ON "sys_hook_deliveries" USING btree (action, created_at);
-- Name: idx_hook_delivery_event_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_hook_delivery_event_created_at ON "sys_hook_deliveries" USING btree (event_type, created_at);
-- Name: idx_hook_delivery_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_hook_delivery_tenant_created_at ON "sys_hook_deliveries" USING btree (tenant_id, created_at);
-- Name: idx_iam_application_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_iam_application_tenant_id ON "iam_applications" USING btree (tenant_id);
-- Name: idx_iam_authorization_code_client_expires; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_iam_authorization_code_client_expires ON "iam_authorization_codes" USING btree (client_id, expires_at);
-- Name: idx_internal_msg_cat_tenant_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_internal_msg_cat_tenant_code ON "internal_message_categories" USING btree (tenant_id, code);
-- Name: idx_internal_msg_cat_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_cat_tenant_created_at ON "internal_message_categories" USING btree (tenant_id, created_at);
-- Name: idx_internal_msg_cat_tenant_created_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_cat_tenant_created_by ON "internal_message_categories" USING btree (tenant_id, created_by);
-- Name: idx_internal_msg_cat_tenant_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_cat_tenant_enabled ON "internal_message_categories" USING btree (tenant_id, is_enabled);
-- Name: idx_internal_msg_cat_tenant_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_cat_tenant_name ON "internal_message_categories" USING btree (tenant_id, name);
-- Name: idx_internal_msg_recipient_message_recipient; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_recipient_message_recipient ON "internal_message_recipients" USING btree (message_id, recipient_user_id);
-- Name: idx_internal_msg_recipient_recipient_status_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_recipient_recipient_status_created_at ON "internal_message_recipients" USING btree (recipient_user_id, status, created_at);
-- Name: idx_internal_msg_recipient_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_recipient_tenant_created_at ON "internal_message_recipients" USING btree (tenant_id, created_at);
-- Name: idx_internal_msg_recipient_tenant_message; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_recipient_tenant_message ON "internal_message_recipients" USING btree (tenant_id, message_id);
-- Name: idx_internal_msg_recipient_tenant_recipient_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_recipient_tenant_recipient_created_at ON "internal_message_recipients" USING btree (tenant_id, recipient_user_id, created_at);
-- Name: idx_internal_msg_recipient_tenant_status_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_recipient_tenant_status_created_at ON "internal_message_recipients" USING btree (tenant_id, status, created_at);
-- Name: idx_internal_msg_tenant_category; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_tenant_category ON "internal_messages" USING btree (tenant_id, category_id);
-- Name: idx_internal_msg_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_tenant_created_at ON "internal_messages" USING btree (tenant_id, created_at);
-- Name: idx_internal_msg_tenant_created_by_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_tenant_created_by_created_at ON "internal_messages" USING btree (tenant_id, created_by, created_at);
-- Name: idx_internal_msg_tenant_sender_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_tenant_sender_created_at ON "internal_messages" USING btree (tenant_id, sender_id, created_at);
-- Name: idx_internal_msg_tenant_status_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_internal_msg_tenant_status_created_at ON "internal_messages" USING btree (tenant_id, status, created_at);
-- Name: idx_notification_tpl_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_notification_tpl_enabled ON "notification_templates" USING btree (is_enabled);
-- Name: idx_org_contact_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_contact_user_id ON "sys_org_units" USING btree (contact_user_id);
-- Name: idx_org_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_created_at ON "sys_org_units" USING btree (created_at);
-- Name: idx_org_created_by_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_created_by_created_at ON "sys_org_units" USING btree (created_by, created_at);
-- Name: idx_org_end_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_end_at ON "sys_org_units" USING btree (end_at);
-- Name: idx_org_external_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_external_id ON "sys_org_units" USING btree (external_id);
-- Name: idx_org_is_legal_entity; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_is_legal_entity ON "sys_org_units" USING btree (is_legal_entity);
-- Name: idx_org_leader_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_leader_id ON "sys_org_units" USING btree (leader_id);
-- Name: idx_org_parent_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_parent_id ON "sys_org_units" USING btree (parent_id);
-- Name: idx_org_start_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_start_at ON "sys_org_units" USING btree (start_at);
-- Name: idx_org_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_tenant_created_at ON "sys_org_units" USING btree (tenant_id, created_at);
-- Name: idx_org_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_tenant_id ON "sys_org_units" USING btree (tenant_id);
-- Name: idx_org_tenant_path; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_tenant_path ON "sys_org_units" USING btree (tenant_id, path);
-- Name: idx_org_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_org_type ON "sys_org_units" USING btree (type);
-- Name: idx_perm_api_path_method; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_api_path_method ON "sys_permission_apis" USING btree (path, method);
-- Name: idx_perm_api_permission_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_api_permission_id ON "sys_permission_apis" USING btree (permission_id);
-- Name: idx_perm_group_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_group_id ON "sys_permissions" USING btree (group_id);
-- Name: idx_perm_group_module; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_group_module ON "sys_permission_groups" USING btree (module);
-- Name: idx_perm_group_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_group_name ON "sys_permission_groups" USING btree (name);
-- Name: idx_perm_group_parent_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_group_parent_id ON "sys_permission_groups" USING btree (parent_id);
-- Name: idx_perm_menu_menu_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_menu_menu_id ON "sys_permission_menus" USING btree (menu_id);
-- Name: idx_perm_menu_permission_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_menu_permission_id ON "sys_permission_menus" USING btree (permission_id);
-- Name: idx_perm_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_name ON "sys_permissions" USING btree (name);
-- Name: idx_perm_policy_engine; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_policy_engine ON "sys_permission_policies" USING btree (policy_engine);
-- Name: idx_perm_policy_perm; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_policy_perm ON "sys_permission_policies" USING btree (permission_id);
-- Name: idx_perm_policy_perm_version; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_policy_perm_version ON "sys_permission_policies" USING btree (permission_id, version);
-- Name: idx_perm_policy_version; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_perm_policy_version ON "sys_permission_policies" USING btree (version);
-- Name: idx_permission_audit_target; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_permission_audit_target ON "sys_permission_audit_logs" USING btree (target_type, target_id);
-- Name: idx_permission_audit_tenant_action_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_permission_audit_tenant_action_created_at ON "sys_permission_audit_logs" USING btree (tenant_id, action, created_at);
-- Name: idx_permission_audit_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_permission_audit_tenant_created_at ON "sys_permission_audit_logs" USING btree (tenant_id, created_at);
-- Name: idx_permission_audit_tenant_ip; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_permission_audit_tenant_ip ON "sys_permission_audit_logs" USING btree (tenant_id, ip_address);
-- Name: idx_permission_audit_tenant_operator_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_permission_audit_tenant_operator_created_at ON "sys_permission_audit_logs" USING btree (tenant_id, operator_id, created_at);
-- Name: idx_permission_audit_tenant_target_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_permission_audit_tenant_target_created_at ON "sys_permission_audit_logs" USING btree (tenant_id, target_type, target_id, created_at);
-- Name: idx_policy_eval_ip_address_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_ip_address_created_at ON "sys_policy_evaluation_logs" USING btree (ip_address, created_at);
-- Name: idx_policy_eval_log_hash; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_log_hash ON "sys_policy_evaluation_logs" USING btree (log_hash);
-- Name: idx_policy_eval_request_method; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_request_method ON "sys_policy_evaluation_logs" USING btree (request_method);
-- Name: idx_policy_eval_request_path; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_request_path ON "sys_policy_evaluation_logs" USING btree (request_path);
-- Name: idx_policy_eval_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_tenant_created_at ON "sys_policy_evaluation_logs" USING btree (tenant_id, created_at);
-- Name: idx_policy_eval_tenant_membership_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_tenant_membership_created_at ON "sys_policy_evaluation_logs" USING btree (tenant_id, membership_id, created_at);
-- Name: idx_policy_eval_tenant_permission_result_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_tenant_permission_result_created_at ON "sys_policy_evaluation_logs" USING btree (tenant_id, permission_id, result, created_at);
-- Name: idx_policy_eval_tenant_policy_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_tenant_policy_created_at ON "sys_policy_evaluation_logs" USING btree (tenant_id, policy_id, created_at);
-- Name: idx_policy_eval_tenant_user_permission_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_tenant_user_permission_created_at ON "sys_policy_evaluation_logs" USING btree (tenant_id, user_id, permission_id, created_at);
-- Name: idx_policy_eval_trace_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_policy_eval_trace_id ON "sys_policy_evaluation_logs" USING btree (trace_id);
-- Name: idx_relation_tuple_obj_rel; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_relation_tuple_obj_rel ON "sys_relation_tuples" USING btree (object, relation);
-- Name: idx_relation_tuple_tenant; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_relation_tuple_tenant ON "sys_relation_tuples" USING btree (tenant_id);
-- Name: idx_relation_tuple_unique; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_relation_tuple_unique ON "sys_relation_tuples" USING btree (object, relation, "user");
-- Name: idx_relation_tuple_user_rel; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_relation_tuple_user_rel ON "sys_relation_tuples" USING btree ("user", relation);
-- Name: idx_risk_event_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_risk_event_tenant_created_at ON "sys_risk_events" USING btree (tenant_id, created_at);
-- Name: idx_risk_event_tenant_level_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_risk_event_tenant_level_created_at ON "sys_risk_events" USING btree (tenant_id, level, created_at);
-- Name: idx_risk_event_tenant_user_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_risk_event_tenant_user_created_at ON "sys_risk_events" USING btree (tenant_id, user_id, created_at);
-- Name: idx_role_metadata_last_synced_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_role_metadata_last_synced_at ON "sys_role_metadata" USING btree (tenant_id, last_synced_at);
-- Name: idx_role_metadata_last_synced_version; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_role_metadata_last_synced_version ON "sys_role_metadata" USING btree (tenant_id, last_synced_version);
-- Name: idx_role_metadata_scope_role; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_role_metadata_scope_role ON "sys_role_metadata" USING btree (tenant_id, scope, role_id);
-- Name: idx_role_metadata_template_lookup; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_role_metadata_template_lookup ON "sys_role_metadata" USING btree (tenant_id, is_template, template_for);
-- Name: idx_role_metadata_tenant_role; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_role_metadata_tenant_role ON "sys_role_metadata" USING btree (tenant_id, role_id);
-- Name: idx_rp_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_rp_created_at ON "sys_role_permissions" USING btree (created_at);
-- Name: idx_rp_created_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_rp_created_by ON "sys_role_permissions" USING btree (created_by);
-- Name: idx_rp_permission_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_rp_permission_id ON "sys_role_permissions" USING btree (permission_id);
-- Name: idx_rp_role_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_rp_role_id ON "sys_role_permissions" USING btree (role_id);
-- Name: idx_rp_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_rp_tenant_id ON "sys_role_permissions" USING btree (tenant_id);
-- Name: idx_rp_tenant_permission; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_rp_tenant_permission ON "sys_role_permissions" USING btree (tenant_id, permission_id);
-- Name: idx_rp_tenant_role; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_rp_tenant_role ON "sys_role_permissions" USING btree (tenant_id, role_id);
-- Name: idx_sys_api_audit_logs_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_created_at ON "sys_api_audit_logs" USING btree (created_at);
-- Name: idx_sys_api_audit_logs_tenant_api_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_api_created_at ON "sys_api_audit_logs" USING btree (tenant_id, api_module, api_operation, created_at);
-- Name: idx_sys_api_audit_logs_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_created_at ON "sys_api_audit_logs" USING btree (tenant_id, created_at);
-- Name: idx_sys_api_audit_logs_tenant_ip_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_ip_created_at ON "sys_api_audit_logs" USING btree (tenant_id, ip_address, created_at);
-- Name: idx_sys_api_audit_logs_tenant_path_method_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_path_method_created_at ON "sys_api_audit_logs" USING btree (tenant_id, path, http_method, created_at);
-- Name: idx_sys_api_audit_logs_tenant_status_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_status_created_at ON "sys_api_audit_logs" USING btree (tenant_id, status_code, success, created_at);
-- Name: idx_sys_api_audit_logs_tenant_trace_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_trace_id ON "sys_api_audit_logs" USING btree (tenant_id, trace_id);
-- Name: idx_sys_api_audit_logs_tenant_user_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_user_created_at ON "sys_api_audit_logs" USING btree (tenant_id, user_id, created_at);
-- Name: idx_sys_api_audit_logs_tenant_username_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_audit_logs_tenant_username_created_at ON "sys_api_audit_logs" USING btree (tenant_id, username, created_at);
-- Name: idx_sys_api_res_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_res_created_at ON "sys_apis" USING btree (created_at);
-- Name: idx_sys_api_res_created_by_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_res_created_by_created_at ON "sys_apis" USING btree (created_by, created_at);
-- Name: idx_sys_api_res_module; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_res_module ON "sys_apis" USING btree (module);
-- Name: idx_sys_api_res_module_path_method_scope; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_api_res_module_path_method_scope ON "sys_apis" USING btree (module, path, method, scope);
-- Name: idx_sys_api_res_path_method; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_res_path_method ON "sys_apis" USING btree (path, method);
-- Name: idx_sys_api_res_scope; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_res_scope ON "sys_apis" USING btree (scope);
-- Name: idx_sys_api_token_hash; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_api_token_hash ON "sys_api_tokens" USING btree (token_hash);
-- Name: idx_sys_api_token_tenant_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_api_token_tenant_name ON "sys_api_tokens" USING btree (tenant_id, name);
-- Name: idx_sys_dict_entries_entry_value; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_entries_entry_value ON "sys_dict_entries" USING btree (entry_value);
-- Name: idx_sys_dict_entries_numeric_value; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_entries_numeric_value ON "sys_dict_entries" USING btree (numeric_value);
-- Name: idx_sys_dict_entries_tenant_entry_value; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_entries_tenant_entry_value ON "sys_dict_entries" USING btree (tenant_id, entry_value);
-- Name: idx_sys_dict_entries_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_entries_tenant_id ON "sys_dict_entries" USING btree (tenant_id);
-- Name: idx_sys_dict_entries_tenant_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_entries_tenant_type ON "sys_dict_entries" USING btree (tenant_id, id);
-- Name: idx_sys_dict_entry_i18n_language_code; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_entry_i18n_language_code ON "sys_dict_entry_i18n" USING btree (language_code);
-- Name: idx_sys_dict_types_is_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_types_is_enabled ON "sys_dict_types" USING btree (is_enabled);
-- Name: idx_sys_dict_types_sort_order; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_types_sort_order ON "sys_dict_types" USING btree (sort_order);
-- Name: idx_sys_dict_types_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_dict_types_tenant_id ON "sys_dict_types" USING btree (tenant_id);
-- Name: idx_sys_identity_provider_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_identity_provider_enabled ON "sys_identity_providers" USING btree (tenant_id, enabled);
-- Name: idx_sys_identity_provider_name; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_identity_provider_name ON "sys_identity_providers" USING btree (tenant_id, name);
-- Name: idx_sys_languages_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_languages_created_at ON "sys_languages" USING btree (created_at);
-- Name: idx_sys_languages_is_default; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_languages_is_default ON "sys_languages" USING btree (is_default);
-- Name: idx_sys_languages_is_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_languages_is_enabled ON "sys_languages" USING btree (is_enabled);
-- Name: idx_sys_languages_language_code; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_languages_language_code ON "sys_languages" USING btree (language_code);
-- Name: idx_sys_languages_language_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_languages_language_name ON "sys_languages" USING btree (language_name);
-- Name: idx_sys_languages_native_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_languages_native_name ON "sys_languages" USING btree (native_name);
-- Name: idx_sys_languages_sort_order; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_languages_sort_order ON "sys_languages" USING btree (sort_order);
-- Name: idx_sys_login_policy_tenant_type_method; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_login_policy_tenant_type_method ON "sys_login_policies" USING btree (tenant_id, type, method);
-- Name: idx_sys_login_policy_tenant_value; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_login_policy_tenant_value ON "sys_login_policies" USING btree (tenant_id, value);
-- Name: idx_sys_menu_alias; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_alias ON "sys_menus" USING btree (alias);
-- Name: idx_sys_menu_component; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_component ON "sys_menus" USING btree (component);
-- Name: idx_sys_menu_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_created_at ON "sys_menus" USING btree (created_at);
-- Name: idx_sys_menu_created_by_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_created_by_created_at ON "sys_menus" USING btree (created_by, created_at);
-- Name: idx_sys_menu_parent; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_parent ON "sys_menus" USING btree (parent_id);
-- Name: idx_sys_menu_parent_name; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_menu_parent_name ON "sys_menus" USING btree (parent_id, name);
-- Name: idx_sys_menu_parent_path; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_menu_parent_path ON "sys_menus" USING btree (parent_id, path);
-- Name: idx_sys_menu_path; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_path ON "sys_menus" USING btree (path);
-- Name: idx_sys_menu_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_status ON "sys_menus" USING btree (status);
-- Name: idx_sys_menu_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_menu_type ON "sys_menus" USING btree (type);
-- Name: idx_sys_notification_delivery_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_notification_delivery_created_at ON "sys_notification_deliveries" USING btree (created_at);
-- Name: idx_sys_notification_delivery_event_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_notification_delivery_event_created_at ON "sys_notification_deliveries" USING btree (event_type, created_at);
-- Name: idx_sys_notification_delivery_event_related; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_notification_delivery_event_related ON "sys_notification_deliveries" USING btree (event_type, related_id);
-- Name: idx_sys_notification_delivery_recipient_user; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_notification_delivery_recipient_user ON "sys_notification_deliveries" USING btree (recipient_user_id);
-- Name: idx_sys_notification_delivery_status_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_notification_delivery_status_created_at ON "sys_notification_deliveries" USING btree (status, created_at);
-- Name: idx_sys_oauth_consent_uid; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_oauth_consent_uid ON "sys_oauth_consents" USING btree (tenant_id, user_id);
-- Name: idx_sys_oauth_consent_uid_cid; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_oauth_consent_uid_cid ON "sys_oauth_consents" USING btree (tenant_id, user_id, client_id);
-- Name: idx_sys_positions_code; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_code ON "sys_positions" USING btree (code);
-- Name: idx_sys_positions_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_created_at ON "sys_positions" USING btree (created_at);
-- Name: idx_sys_positions_end_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_end_at ON "sys_positions" USING btree (end_at);
-- Name: idx_sys_positions_headcount; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_headcount ON "sys_positions" USING btree (headcount);
-- Name: idx_sys_positions_is_key; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_is_key ON "sys_positions" USING btree (is_key_position);
-- Name: idx_sys_positions_level; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_level ON "sys_positions" USING btree (level);
-- Name: idx_sys_positions_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_name ON "sys_positions" USING btree (name);
-- Name: idx_sys_positions_org_unit_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_org_unit_id ON "sys_positions" USING btree (org_unit_id);
-- Name: idx_sys_positions_reports_to; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_reports_to ON "sys_positions" USING btree (reports_to_position_id);
-- Name: idx_sys_positions_sort_order; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_sort_order ON "sys_positions" USING btree (sort_order);
-- Name: idx_sys_positions_start_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_start_at ON "sys_positions" USING btree (start_at);
-- Name: idx_sys_positions_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_status ON "sys_positions" USING btree (status);
-- Name: idx_sys_positions_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_tenant_id ON "sys_positions" USING btree (tenant_id);
-- Name: idx_sys_positions_tenant_is_key; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_tenant_is_key ON "sys_positions" USING btree (tenant_id, is_key_position);
-- Name: idx_sys_positions_tenant_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_tenant_name ON "sys_positions" USING btree (tenant_id, name);
-- Name: idx_sys_positions_tenant_org_unit_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_tenant_org_unit_id ON "sys_positions" USING btree (tenant_id, org_unit_id);
-- Name: idx_sys_positions_tenant_reports_to; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_tenant_reports_to ON "sys_positions" USING btree (tenant_id, reports_to_position_id);
-- Name: idx_sys_positions_tenant_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_tenant_type ON "sys_positions" USING btree (tenant_id, type);
-- Name: idx_sys_positions_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_positions_type ON "sys_positions" USING btree (type);
-- Name: idx_sys_roles_code; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_code ON "sys_roles" USING btree (code);
-- Name: idx_sys_roles_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_created_at ON "sys_roles" USING btree (created_at);
-- Name: idx_sys_roles_created_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_created_by ON "sys_roles" USING btree (created_by);
-- Name: idx_sys_roles_is_protected; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_is_protected ON "sys_roles" USING btree (is_protected);
-- Name: idx_sys_roles_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_name ON "sys_roles" USING btree (name);
-- Name: idx_sys_roles_parent_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_parent_id ON "sys_roles" USING btree (parent_id);
-- Name: idx_sys_roles_sort_order; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_sort_order ON "sys_roles" USING btree (sort_order);
-- Name: idx_sys_roles_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_status ON "sys_roles" USING btree (status);
-- Name: idx_sys_roles_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_tenant_id ON "sys_roles" USING btree (tenant_id);
-- Name: idx_sys_roles_tenant_name; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_roles_tenant_name ON "sys_roles" USING btree (tenant_id, name);
-- Name: idx_sys_task_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_task_tenant_created_at ON "sys_tasks" USING btree (tenant_id, created_at);
-- Name: idx_sys_task_tenant_created_by_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_task_tenant_created_by_created_at ON "sys_tasks" USING btree (tenant_id, created_by, created_at);
-- Name: idx_sys_task_tenant_enable_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_task_tenant_enable_created_at ON "sys_tasks" USING btree (tenant_id, enable, created_at);
-- Name: idx_sys_task_tenant_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_task_tenant_type ON "sys_tasks" USING btree (tenant_id, type);
-- Name: idx_sys_task_tenant_type_name; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_task_tenant_type_name ON "sys_tasks" USING btree (tenant_id, type_name);
-- Name: idx_sys_tenant_admin_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_admin_user_id ON "sys_tenants" USING btree (admin_user_id);
-- Name: idx_sys_tenant_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_tenant_code ON "sys_tenants" USING btree (code) WHERE (deleted_at IS NULL);
-- Name: idx_sys_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_created_at ON "sys_tenants" USING btree (created_at);
-- Name: idx_sys_tenant_created_by_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_created_by_created_at ON "sys_tenants" USING btree (created_by, created_at);
-- Name: idx_sys_tenant_domain; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_domain ON "sys_tenants" USING btree (domain);
-- Name: idx_sys_tenant_expired_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_expired_at ON "sys_tenants" USING btree (expired_at);
-- Name: idx_sys_tenant_name; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_tenant_name ON "sys_tenants" USING btree (name) WHERE (deleted_at IS NULL);
-- Name: idx_sys_tenant_status_audit_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_status_audit_status ON "sys_tenants" USING btree (status, audit_status);
-- Name: idx_sys_tenant_subscription_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_subscription_at ON "sys_tenants" USING btree (subscription_at);
-- Name: idx_sys_tenant_type_expired_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_tenant_type_expired_at ON "sys_tenants" USING btree (type, expired_at);
-- Name: idx_sys_user_backup_code_hash; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_backup_code_hash ON "sys_user_backup_codes" USING btree (code_hash);
-- Name: idx_sys_user_backup_code_tenant_uid; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_backup_code_tenant_uid ON "sys_user_backup_codes" USING btree (tenant_id, user_id);
-- Name: idx_sys_user_cred_tenant_activate_expires_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_activate_expires_at ON "sys_user_credentials" USING btree (tenant_id, activate_token_expires_at);
-- Name: idx_sys_user_cred_tenant_identifier; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_identifier ON "sys_user_credentials" USING btree (tenant_id, identifier);
-- Name: idx_sys_user_cred_tenant_is_primary; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_is_primary ON "sys_user_credentials" USING btree (tenant_id, is_primary);
-- Name: idx_sys_user_cred_tenant_provider; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_provider ON "sys_user_credentials" USING btree (tenant_id, provider);
-- Name: idx_sys_user_cred_tenant_provider_account; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_provider_account ON "sys_user_credentials" USING btree (tenant_id, provider, provider_account_id);
-- Name: idx_sys_user_cred_tenant_status_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_status_created_at ON "sys_user_credentials" USING btree (tenant_id, status, created_at);
-- Name: idx_sys_user_cred_tenant_uid_identity_identifier; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_uid_identity_identifier ON "sys_user_credentials" USING btree (tenant_id, user_id, identity_type, identifier) WHERE (deleted_at IS NULL);
-- Name: idx_sys_user_cred_tenant_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_cred_tenant_user_id ON "sys_user_credentials" USING btree (tenant_id, user_id);
-- Name: idx_sys_user_identity_email; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_identity_email ON "sys_user_identities" USING btree (tenant_id, email);
-- Name: idx_sys_user_identity_ext; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_identity_ext ON "sys_user_identities" USING btree (tenant_id, provider_id, external_id);
-- Name: idx_sys_user_identity_uid; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_identity_uid ON "sys_user_identities" USING btree (tenant_id, user_id);
-- Name: idx_sys_user_mfa_tenant_uid_method; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_mfa_tenant_uid_method ON "sys_user_mfa_factors" USING btree (tenant_id, user_id, method);
-- Name: idx_sys_user_mfa_tenant_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_mfa_tenant_user_id ON "sys_user_mfa_factors" USING btree (tenant_id, user_id);
-- Name: idx_sys_user_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_tenant_created_at ON "sys_users" USING btree (tenant_id, created_at);
-- Name: idx_sys_user_tenant_created_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_tenant_created_by ON "sys_users" USING btree (tenant_id, created_by);
-- Name: idx_sys_user_tenant_email; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_tenant_email ON "sys_users" USING btree (tenant_id, email) WHERE (deleted_at IS NULL);
-- Name: idx_sys_user_tenant_last_login_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_tenant_last_login_at ON "sys_users" USING btree (tenant_id, last_login_at);
-- Name: idx_sys_user_tenant_last_login_ip; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_tenant_last_login_ip ON "sys_users" USING btree (tenant_id, last_login_ip);
-- Name: idx_sys_user_tenant_mobile; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_tenant_mobile ON "sys_users" USING btree (tenant_id, mobile);
-- Name: idx_sys_user_tenant_username; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_tenant_username ON "sys_users" USING btree (tenant_id, username) WHERE (deleted_at IS NULL);
-- Name: idx_sys_user_webauthn_credential_id; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS idx_sys_user_webauthn_credential_id ON "sys_user_webauthn_credentials" USING btree (credential_id);
-- Name: idx_sys_user_webauthn_tenant_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_sys_user_webauthn_tenant_user_id ON "sys_user_webauthn_credentials" USING btree (tenant_id, user_id);
-- Name: idx_uou_assigned_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_assigned_at ON "sys_user_org_units" USING btree (assigned_at);
-- Name: idx_uou_assigned_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_assigned_by ON "sys_user_org_units" USING btree (assigned_by);
-- Name: idx_uou_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_created_at ON "sys_user_org_units" USING btree (created_at);
-- Name: idx_uou_created_by_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_created_by_created_at ON "sys_user_org_units" USING btree (created_by, created_at);
-- Name: idx_uou_end_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_end_at ON "sys_user_org_units" USING btree (end_at);
-- Name: idx_uou_is_primary; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_is_primary ON "sys_user_org_units" USING btree (is_primary);
-- Name: idx_uou_org_unit_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_org_unit_id ON "sys_user_org_units" USING btree (org_unit_id);
-- Name: idx_uou_position_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_position_id ON "sys_user_org_units" USING btree (position_id);
-- Name: idx_uou_start_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_start_at ON "sys_user_org_units" USING btree (start_at);
-- Name: idx_uou_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_status ON "sys_user_org_units" USING btree (status);
-- Name: idx_uou_tenant_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_tenant_created_at ON "sys_user_org_units" USING btree (tenant_id, created_at);
-- Name: idx_uou_tenant_org_unit; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_tenant_org_unit ON "sys_user_org_units" USING btree (tenant_id, org_unit_id);
-- Name: idx_uou_tenant_user; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_tenant_user ON "sys_user_org_units" USING btree (tenant_id, user_id);
-- Name: idx_uou_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_uou_user_id ON "sys_user_org_units" USING btree (user_id);
-- Name: idx_up_assigned_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_assigned_by ON "sys_user_positions" USING btree (assigned_by);
-- Name: idx_up_is_primary; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_is_primary ON "sys_user_positions" USING btree (is_primary);
-- Name: idx_up_position_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_position_id ON "sys_user_positions" USING btree (position_id);
-- Name: idx_up_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_status ON "sys_user_positions" USING btree (status);
-- Name: idx_up_tenant_assigned_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_tenant_assigned_by ON "sys_user_positions" USING btree (tenant_id, assigned_by);
-- Name: idx_up_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_tenant_id ON "sys_user_positions" USING btree (tenant_id);
-- Name: idx_up_tenant_position; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_tenant_position ON "sys_user_positions" USING btree (tenant_id, position_id);
-- Name: idx_up_tenant_user; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_tenant_user ON "sys_user_positions" USING btree (tenant_id, user_id);
-- Name: idx_up_tenant_user_primary; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_tenant_user_primary ON "sys_user_positions" USING btree (tenant_id, user_id, is_primary);
-- Name: idx_up_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_up_user_id ON "sys_user_positions" USING btree (user_id);
-- Name: idx_ur_assigned_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_assigned_by ON "sys_user_roles" USING btree (assigned_by);
-- Name: idx_ur_is_primary; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_is_primary ON "sys_user_roles" USING btree (is_primary);
-- Name: idx_ur_role_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_role_id ON "sys_user_roles" USING btree (role_id);
-- Name: idx_ur_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_status ON "sys_user_roles" USING btree (status);
-- Name: idx_ur_tenant_assigned_by; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_tenant_assigned_by ON "sys_user_roles" USING btree (tenant_id, assigned_by);
-- Name: idx_ur_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_tenant_id ON "sys_user_roles" USING btree (tenant_id);
-- Name: idx_ur_tenant_role; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_tenant_role ON "sys_user_roles" USING btree (tenant_id, role_id);
-- Name: idx_ur_tenant_user; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_tenant_user ON "sys_user_roles" USING btree (tenant_id, user_id);
-- Name: idx_ur_tenant_user_primary; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_tenant_user_primary ON "sys_user_roles" USING btree (tenant_id, user_id, is_primary);
-- Name: idx_ur_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS idx_ur_user_id ON "sys_user_roles" USING btree (user_id);
-- Name: loginauditlog_action_type; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_action_type ON "sys_login_audit_logs" USING btree (action_type);
-- Name: loginauditlog_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_created_at ON "sys_login_audit_logs" USING btree (created_at);
-- Name: loginauditlog_ip_address; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_ip_address ON "sys_login_audit_logs" USING btree (ip_address);
-- Name: loginauditlog_ip_address_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_ip_address_created_at ON "sys_login_audit_logs" USING btree (ip_address, created_at);
-- Name: loginauditlog_request_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_request_id ON "sys_login_audit_logs" USING btree (request_id);
-- Name: loginauditlog_session_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_session_id ON "sys_login_audit_logs" USING btree (session_id);
-- Name: loginauditlog_status; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_status ON "sys_login_audit_logs" USING btree (status);
-- Name: loginauditlog_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_tenant_id ON "sys_login_audit_logs" USING btree (tenant_id);
-- Name: loginauditlog_tenant_id_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_tenant_id_created_at ON "sys_login_audit_logs" USING btree (tenant_id, created_at);
-- Name: loginauditlog_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_user_id ON "sys_login_audit_logs" USING btree (user_id);
-- Name: loginauditlog_username; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS loginauditlog_username ON "sys_login_audit_logs" USING btree (username);
-- Name: monitoralertrule_metric_is_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS monitoralertrule_metric_is_enabled ON "sys_monitor_alert_rules" USING btree (metric, is_enabled);
-- Name: notification_preferences_user_id_key; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS notification_preferences_user_id_key ON "notification_preferences" USING btree (user_id);
-- Name: operationauditlog_action; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_action ON "sys_operation_audit_logs" USING btree (action);
-- Name: operationauditlog_action_success_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_action_success_created_at ON "sys_operation_audit_logs" USING btree (action, success, created_at);
-- Name: operationauditlog_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_created_at ON "sys_operation_audit_logs" USING btree (created_at);
-- Name: operationauditlog_ip_address; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_ip_address ON "sys_operation_audit_logs" USING btree (ip_address);
-- Name: operationauditlog_ip_address_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_ip_address_created_at ON "sys_operation_audit_logs" USING btree (ip_address, created_at);
-- Name: operationauditlog_log_hash; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_log_hash ON "sys_operation_audit_logs" USING btree (log_hash);
-- Name: operationauditlog_request_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_request_id ON "sys_operation_audit_logs" USING btree (request_id);
-- Name: operationauditlog_resource_type_resource_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_resource_type_resource_id ON "sys_operation_audit_logs" USING btree (resource_type, resource_id);
-- Name: operationauditlog_sensitive_level; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_sensitive_level ON "sys_operation_audit_logs" USING btree (sensitive_level);
-- Name: operationauditlog_success; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_success ON "sys_operation_audit_logs" USING btree (success);
-- Name: operationauditlog_tenant_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_tenant_id ON "sys_operation_audit_logs" USING btree (tenant_id);
-- Name: operationauditlog_tenant_id_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_tenant_id_created_at ON "sys_operation_audit_logs" USING btree (tenant_id, created_at);
-- Name: operationauditlog_tenant_id_user_id_created_at; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_tenant_id_user_id_created_at ON "sys_operation_audit_logs" USING btree (tenant_id, user_id, created_at);
-- Name: operationauditlog_trace_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_trace_id ON "sys_operation_audit_logs" USING btree (trace_id);
-- Name: operationauditlog_user_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_user_id ON "sys_operation_audit_logs" USING btree (user_id);
-- Name: operationauditlog_username; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS operationauditlog_username ON "sys_operation_audit_logs" USING btree (username);
-- Name: scimexternalid_tenant_id_resource_type_external_id; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS scimexternalid_tenant_id_resource_type_external_id ON "sys_scim_external_ids" USING btree (tenant_id, resource_type, external_id);
-- Name: scimexternalid_tenant_id_resource_type_resource_id; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS scimexternalid_tenant_id_resource_type_resource_id ON "sys_scim_external_ids" USING btree (tenant_id, resource_type, resource_id);
-- Name: scimprovisiontarget_tenant_id_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS scimprovisiontarget_tenant_id_enabled ON "sys_scim_provision_targets" USING btree (tenant_id, enabled);
-- Name: scimprovisiontarget_tenant_id_name; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS scimprovisiontarget_tenant_id_name ON "sys_scim_provision_targets" USING btree (tenant_id, name);
-- Name: scimtoken_tenant_id_enabled; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS scimtoken_tenant_id_enabled ON "sys_scim_tokens" USING btree (tenant_id, enabled);
-- Name: scimtoken_tenant_id_token_hash; Type: INDEX; Schema: public; Owner: -
CREATE INDEX IF NOT EXISTS scimtoken_tenant_id_token_hash ON "sys_scim_tokens" USING btree (tenant_id, token_hash);
-- Name: sys_monitor_alert_rules_name_key; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS sys_monitor_alert_rules_name_key ON "sys_monitor_alert_rules" USING btree (name);
-- Name: sys_scim_tokens_token_hash_key; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS sys_scim_tokens_token_hash_key ON "sys_scim_tokens" USING btree (token_hash);
-- Name: uidx_sys_api_audit_logs_tenant_log_hash; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uidx_sys_api_audit_logs_tenant_log_hash ON "sys_api_audit_logs" USING btree (tenant_id, log_hash);
-- Name: uidx_sys_api_audit_logs_tenant_request_id; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uidx_sys_api_audit_logs_tenant_request_id ON "sys_api_audit_logs" USING btree (tenant_id, request_id);
-- Name: uidx_sys_login_policy_tenant_target_type_method; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uidx_sys_login_policy_tenant_target_type_method ON "sys_login_policies" USING btree (tenant_id, target_id, type, method);
-- Name: uidx_sys_notification_channel_name; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uidx_sys_notification_channel_name ON "sys_notification_channels" USING btree (name);
-- Name: uidx_sys_notification_delivery_request_channel; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uidx_sys_notification_delivery_request_channel ON "sys_notification_deliveries" USING btree (request_id, channel);
-- Name: uidx_sys_notification_rule_event_type; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uidx_sys_notification_rule_event_type ON "sys_notification_rules" USING btree (event_type);
-- Name: uix_iam_application_client_id; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_iam_application_client_id ON "iam_applications" USING btree (client_id) WHERE (deleted_at IS NULL);
-- Name: uix_iam_authorization_code_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_iam_authorization_code_code ON "iam_authorization_codes" USING btree (code);
-- Name: uix_org_tenant_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_org_tenant_code ON "sys_org_units" USING btree (tenant_id, code);
-- Name: uix_org_tenant_parent_name; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_org_tenant_parent_name ON "sys_org_units" USING btree (tenant_id, parent_id, name);
-- Name: uix_org_tenant_parent_path; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_org_tenant_parent_path ON "sys_org_units" USING btree (tenant_id, parent_id, path);
-- Name: uix_perm_api_permission_endpoint; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_perm_api_permission_endpoint ON "sys_permission_apis" USING btree (permission_id, path, method);
-- Name: uix_perm_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_perm_code ON "sys_permissions" USING btree (code);
-- Name: uix_perm_menu_permission_menu_id; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_perm_menu_permission_menu_id ON "sys_permission_menus" USING btree (permission_id, menu_id);
-- Name: uix_rp_role_permission; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_rp_role_permission ON "sys_role_permissions" USING btree (role_id, permission_id);
-- Name: uix_rp_tenant_role_permission; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_rp_tenant_role_permission ON "sys_role_permissions" USING btree (tenant_id, role_id, permission_id);
-- Name: uix_sys_dict_entries_tenant_type_value; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_sys_dict_entries_tenant_type_value ON "sys_dict_entries" USING btree (tenant_id, id, entry_value);
-- Name: uix_sys_dict_types_tenant_type_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_sys_dict_types_tenant_type_code ON "sys_dict_types" USING btree (tenant_id, type_code);
-- Name: uix_sys_languages_language_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_sys_languages_language_code ON "sys_languages" USING btree (language_code);
-- Name: uix_sys_positions_tenant_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_sys_positions_tenant_code ON "sys_positions" USING btree (tenant_id, code);
-- Name: uix_sys_roles_tenant_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_sys_roles_tenant_code ON "sys_roles" USING btree (tenant_id, code) WHERE (deleted_at IS NULL);
-- Name: uix_uou_tenant_user_org_pos; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_uou_tenant_user_org_pos ON "sys_user_org_units" USING btree (tenant_id, user_id, org_unit_id, position_id);
-- Name: uix_uou_tenant_user_primary; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_uou_tenant_user_primary ON "sys_user_org_units" USING btree (tenant_id, user_id, is_primary);
-- Name: uix_up_tenant_user_pos; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_up_tenant_user_pos ON "sys_user_positions" USING btree (tenant_id, user_id, position_id);
-- Name: uix_ur_tenant_user_role; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uix_ur_tenant_user_role ON "sys_user_roles" USING btree (tenant_id, user_id, role_id);
-- Name: uk_notification_tpl_code; Type: INDEX; Schema: public; Owner: -
CREATE UNIQUE INDEX IF NOT EXISTS uk_notification_tpl_code ON "notification_templates" USING btree (code);
-- Name: sys_dict_entries sys_dict_entries_sys_dict_types_entries; Type: FK CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_dict_entries"
    ADD CONSTRAINT sys_dict_entries_sys_dict_types_entries FOREIGN KEY (type_id) REFERENCES public.sys_dict_types(id) ON DELETE CASCADE;
-- Name: sys_dict_entry_i18n sys_dict_entry_i18n_sys_dict_entries_i18ns; Type: FK CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_dict_entry_i18n"
    ADD CONSTRAINT sys_dict_entry_i18n_sys_dict_entries_i18ns FOREIGN KEY (entry_id) REFERENCES public.sys_dict_entries(id) ON DELETE CASCADE;
-- Name: sys_menus sys_menus_sys_menus_children; Type: FK CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_menus"
    ADD CONSTRAINT sys_menus_sys_menus_children FOREIGN KEY (parent_id) REFERENCES public.sys_menus(id) ON DELETE SET NULL;
-- Name: sys_org_units sys_org_units_sys_org_units_children; Type: FK CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_org_units"
    ADD CONSTRAINT sys_org_units_sys_org_units_children FOREIGN KEY (parent_id) REFERENCES public.sys_org_units(id) ON DELETE SET NULL;
-- Name: sys_permission_groups sys_permission_groups_sys_permission_groups_children; Type: FK CONSTRAINT; Schema: public; Owner: -
ALTER TABLE ONLY "sys_permission_groups"
    ADD CONSTRAINT sys_permission_groups_sys_permission_groups_children FOREIGN KEY (parent_id) REFERENCES public.sys_permission_groups(id) ON DELETE SET NULL;

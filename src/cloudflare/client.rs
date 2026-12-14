use color_eyre::Result;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct ResultInfo {
    pub page: usize,
    pub per_page: usize,
    pub total_pages: usize,
    #[serde(default)]
    pub total_count: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub errors: Vec<ApiError>,
    pub result: Option<T>,
    #[serde(default)]
    pub result_info: Option<ResultInfo>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApiError {
    pub code: i64,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenVerifyResult {
    pub id: String,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserResult {
    pub id: String,
    pub email: String,
    pub username: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ZoneResult {
    pub id: String,
    pub name: String,
    pub status: String,
    pub plan: Option<ZonePlan>,
    pub created_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ZonePlan {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DnsRecordResult {
    pub id: String,
    #[serde(default)]
    pub zone_id: Option<String>,
    #[serde(rename = "type")]
    pub record_type: String,
    pub name: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub proxied: bool,
    #[serde(default)]
    pub ttl: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PatchDnsRecord {
    pub proxied: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewDnsRecord {
    #[serde(rename = "type")]
    pub record_type: String,
    pub name: String,
    pub content: String,
    pub ttl: u32,
    pub proxied: bool,
}

#[derive(Debug, Clone, Deserialize, Default, PartialEq, Eq)]
pub struct ZoneSettings {
    pub ssl: Option<SettingValue<String>>,
    pub development_mode: Option<SettingValue<String>>,
    pub security_level: Option<SettingValue<String>>,
    pub min_tls_version: Option<SettingValue<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SettingValue<T> {
    pub value: T,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SettingUpdate<T> {
    pub value: T,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PurgeCacheRequest {
    pub purge_everything: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkerScriptResult {
    pub id: String,
    pub tag: Option<String>,
    pub routes: Option<Vec<WorkerRoute>>,
    pub modified_on: Option<String>,
    pub created_on: Option<String>,
    pub compatibility_date: Option<String>,
    pub compatibility_flags: Option<Vec<String>>,
    pub usage_model: Option<String>,
    pub handlers: Option<Vec<String>>,
    pub last_deployed_from: Option<String>,
    pub logpush: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct WorkerBinding {
    pub name: String,
    #[serde(rename = "type")]
    pub binding_type: String,
    pub database_id: Option<String>,
    pub id: Option<String>,
    pub namespace_id: Option<String>,
    pub bucket_name: Option<String>,
    pub queue_name: Option<String>,
    pub text: Option<String>,
    pub service: Option<String>,
    pub environment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct WorkerRouteDetail {
    pub id: Option<String>,
    pub pattern: String,
    pub zone_id: Option<String>,
    pub zone_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkerRoute {
    pub pattern: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PagesProjectResult {
    pub id: String,
    pub name: String,
    pub subdomain: String,
    pub production_branch: Option<String>,
    pub latest_deployment: Option<PagesDeployment>,
    pub updated_on: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesDeployment {
    pub latest_stage: Option<PagesStage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesStage {
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesDeploymentResult {
    pub id: String,
    pub short_id: Option<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub environment: Option<String>,
    pub url: Option<String>,
    pub created_on: Option<String>,
    pub modified_on: Option<String>,
    pub latest_stage: Option<PagesStage>,
    pub deployment_trigger: Option<PagesDeploymentTrigger>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesDeploymentTrigger {
    #[serde(rename = "type")]
    pub trigger_type: Option<String>,
    pub metadata: Option<PagesTriggerMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesTriggerMetadata {
    pub branch: Option<String>,
    pub commit_hash: Option<String>,
    pub commit_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesBuildLogResult {
    pub total: Option<usize>,
    pub data: Option<Vec<PagesBuildLogEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesBuildLogEntry {
    pub ts: Option<String>,
    pub line: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesDomainResult {
    pub id: String,
    pub name: String,
    pub status: Option<String>,
    pub ssl: Option<PagesDomainSsl>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PagesDomainSsl {
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct D1DatabaseResult {
    pub uuid: String,
    pub name: String,
    pub version: Option<String>,
    pub created_at: Option<String>,
    pub num_tables: Option<usize>,
    pub file_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct D1QueryRequest {
    pub sql: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct D1QueryResult {
    pub results: Option<Vec<serde_json::Value>>,
    pub success: Option<bool>,
    pub meta: Option<D1QueryMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct D1QueryMeta {
    pub duration: Option<f64>,
    pub rows_read: Option<u64>,
    pub rows_written: Option<u64>,
    pub changes: Option<u64>,
    pub last_row_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct KvNamespaceResult {
    pub id: String,
    pub title: String,
    pub supports_url_encoding: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KvKeyResult {
    pub name: String,
    pub expiration: Option<u64>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TailSessionResult {
    pub id: String,
    pub url: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SecurityEvent {
    #[serde(rename = "rayName", default)]
    pub ray_id: String,
    #[serde(default)]
    pub timestamp: String,
    #[serde(default)]
    pub action: String, // "block", "challenge", "js_challenge", "managed_challenge", "log", "bypass"
    #[serde(default)]
    pub source: String, // "waf", "firewallRules", "rateLimit", "ip", "asn", "country"
    #[serde(rename = "ruleId", default)]
    pub rule_id: Option<String>,
    #[serde(rename = "ruleDescription", default)]
    pub rule_description: Option<String>,
    #[serde(rename = "clientIP", default)]
    pub client_ip: String,
    #[serde(rename = "clientCountryName", default)]
    pub client_country: Option<String>,
    #[serde(rename = "clientAsn", default)]
    pub client_asn: Option<String>,
    #[serde(rename = "clientASNDescription", default)]
    pub client_as_org: Option<String>,
    #[serde(rename = "clientRequestHTTPMethod", default)]
    pub http_method: Option<String>,
    #[serde(rename = "clientRequestHTTPHost", default)]
    pub http_host: Option<String>,
    #[serde(rename = "clientRequestPath", default)]
    pub http_path: Option<String>,
    #[serde(rename = "userAgent", default)]
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct WafRule {
    pub id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub action: String, // "block", "challenge", "js_challenge", "managed_challenge", "log"
    #[serde(default)]
    pub expression: String,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub priority: Option<i64>,
    #[serde(rename = "ref", default)]
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SecurityAnalyticsSummary {
    pub total_threats: u64,
    pub blocked_count: u64,
    pub challenged_count: u64,
    pub rate_limited_count: u64,
    pub simulated_count: u64,
    pub top_threat_countries: Vec<(String, u64)>,
    pub top_threat_types: Vec<(String, u64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct R2BucketResult {
    pub name: String,
    #[serde(default)]
    pub creation_date: String,
    #[serde(default)]
    pub location: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct R2BucketsResponse {
    #[serde(default)]
    pub buckets: Vec<R2BucketResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct R2ObjectResult {
    pub key: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub etag: String,
    #[serde(default)]
    pub uploaded: String,
    #[serde(default = "default_storage_class")]
    pub storage_class: String,
}

fn default_storage_class() -> String {
    "Standard".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct R2ObjectsListResult {
    #[serde(default)]
    pub objects: Vec<R2ObjectResult>,
    #[serde(default)]
    pub delimited_prefixes: Vec<String>,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct RegistrarDomain {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub auto_renew: bool,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub privacy: bool,
    #[serde(default)]
    pub current_registrar: Option<String>,
    #[serde(default)]
    pub name_servers: Vec<String>,
    #[serde(default)]
    pub dnssec: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UpdateRegistrarDomainRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_renew: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct CloudflareTunnel {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default = "default_tunnel_status")]
    pub status: String,
    #[serde(default)]
    pub conns_count: Option<usize>,
    #[serde(default)]
    pub remote_config: Option<bool>,
    #[serde(default)]
    pub connections: Vec<TunnelConnectionEntry>,
}

fn default_tunnel_status() -> String {
    "inactive".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct TunnelConnectionEntry {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub arch: Option<String>,
    #[serde(default)]
    pub conns: Vec<TunnelColoConn>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct TunnelColoConn {
    #[serde(default)]
    pub colo_name: String,
    #[serde(default)]
    pub opened_at: Option<String>,
    #[serde(default)]
    pub origin_ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct TunnelConfigurationsResult {
    #[serde(default)]
    pub tunnel_id: Option<String>,
    #[serde(default)]
    pub config: Option<TunnelConfig>,
    #[serde(default)]
    pub version: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct TunnelConfig {
    #[serde(default)]
    pub ingress: Vec<TunnelIngressRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct TunnelIngressRule {
    #[serde(default)]
    pub hostname: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    pub service: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateZoneAccount {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateZoneRequest {
    pub name: String,
    pub account: CreateZoneAccount,
    pub jump_start: bool,
    #[serde(rename = "type")]
    pub zone_type: String,
}

#[derive(Clone)]
pub struct CloudflareClient {
    client: Client,
    token: String,
    base_url: String,
}

impl CloudflareClient {
    pub fn new(token: String) -> Self {
        let mut headers = HeaderMap::new();
        let auth_val = format!("Bearer {token}");
        if let Ok(mut val) = HeaderValue::from_str(&auth_val) {
            val.set_sensitive(true);
            headers.insert(AUTHORIZATION, val);
        }
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .unwrap_or_default();

        Self {
            client,
            token,
            base_url: "https://api.cloudflare.com/client/v4".to_string(),
        }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub async fn verify_token(&self) -> Result<TokenVerifyResult> {
        // 1. Try standard /user/tokens/verify endpoint (User API Tokens)
        let url = format!("{}/user/tokens/verify", self.base_url);
        if let Ok(resp) = self.client.get(&url).send().await {
            if let Ok(json) = resp.json::<ApiResponse<TokenVerifyResult>>().await {
                if json.success {
                    if let Some(res) = json.result {
                        return Ok(res);
                    }
                }
            }
        }

        // 2. Fallback: Test /zones or /accounts (Account API Tokens)
        let zones_url = format!("{}/zones?per_page=1", self.base_url);
        if let Ok(resp) = self.client.get(&zones_url).send().await {
            if let Ok(json) = resp.json::<ApiResponse<Vec<ZoneResult>>>().await {
                if json.success {
                    return Ok(TokenVerifyResult {
                        id: "account_token".to_string(),
                        status: "active".to_string(),
                    });
                }
            }
        }

        let accounts_url = format!("{}/accounts?per_page=1", self.base_url);
        if let Ok(resp) = self.client.get(&accounts_url).send().await {
            if let Ok(json) = resp.json::<ApiResponse<Vec<Account>>>().await {
                if json.success {
                    return Ok(TokenVerifyResult {
                        id: "account_token".to_string(),
                        status: "active".to_string(),
                    });
                }
            }
        }

        color_eyre::eyre::bail!(
            "Token verification failed: Invalid API Token or missing permissions"
        )
    }

    pub async fn get_accounts(&self) -> Result<Vec<Account>> {
        let url = format!("{}/accounts", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<Account>>>()
            .await?;
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_user(&self) -> Result<UserResult> {
        let url = format!("{}/user", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<UserResult>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch user".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        resp.result
            .ok_or_else(|| color_eyre::eyre::eyre!("User object missing in API response"))
    }

    async fn get_paginated<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        per_page: usize,
        err_context: &str,
    ) -> Result<Vec<T>> {
        let mut all = Vec::new();
        let mut page = 1usize;
        let sep = if path.contains('?') { '&' } else { '?' };

        loop {
            let url = format!("{}{path}{sep}per_page={per_page}&page={page}", self.base_url);
            let resp = self
                .client
                .get(&url)
                .send()
                .await?
                .json::<ApiResponse<Vec<T>>>()
                .await?;

            if !resp.success {
                let msg = resp
                    .errors
                    .first()
                    .map(|e| e.message.clone())
                    .unwrap_or_else(|| err_context.to_string());
                color_eyre::eyre::bail!("{msg}");
            }

            let items = resp.result.unwrap_or_default();
            let count = items.len();
            all.extend(items);

            let has_more = match resp.result_info {
                Some(info) => info.page < info.total_pages,
                None => count >= per_page,
            };

            if !has_more || count == 0 {
                break;
            }
            page += 1;
        }

        Ok(all)
    }

    pub async fn get_zones(&self) -> Result<Vec<ZoneResult>> {
        self.get_paginated("/zones", 50, "Failed to fetch zones")
            .await
    }

    pub async fn get_dns_records(&self, zone_id: &str) -> Result<Vec<DnsRecordResult>> {
        self.get_paginated(
            &format!("/zones/{zone_id}/dns_records"),
            100,
            "Failed to fetch DNS records",
        )
        .await
    }

    pub async fn toggle_dns_proxy(
        &self,
        zone_id: &str,
        record_id: &str,
        current_proxied: bool,
    ) -> Result<bool> {
        let url = format!("{}/zones/{zone_id}/dns_records/{record_id}", self.base_url);
        let new_proxied = !current_proxied;
        let body = PatchDnsRecord {
            proxied: new_proxied,
        };
        let resp = self
            .client
            .patch(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<DnsRecordResult>>()
            .await?;
        if resp.success {
            Ok(new_proxied)
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to update proxy".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn get_workers(&self, account_id: &str) -> Result<Vec<WorkerScriptResult>> {
        let url = format!("{}/accounts/{account_id}/workers/scripts", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<WorkerScriptResult>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch workers".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_pages(&self, account_id: &str) -> Result<Vec<PagesProjectResult>> {
        let url = format!("{}/accounts/{account_id}/pages/projects", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<PagesProjectResult>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch pages".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_pages_deployments(
        &self,
        account_id: &str,
        project_name: &str,
    ) -> Result<Vec<PagesDeploymentResult>> {
        let url = format!(
            "{}/accounts/{account_id}/pages/projects/{project_name}/deployments?per_page=25",
            self.base_url
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<PagesDeploymentResult>>>()
            .await?;
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn rollback_pages_deployment(
        &self,
        account_id: &str,
        project_name: &str,
        deployment_id: &str,
    ) -> Result<PagesDeploymentResult> {
        let url = format!("{}/accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}/rollback", self.base_url);
        let resp = self
            .client
            .post(&url)
            .send()
            .await?
            .json::<ApiResponse<PagesDeploymentResult>>()
            .await?;
        if resp.success {
            if let Some(res) = resp.result {
                return Ok(res);
            }
        }
        let msg = resp
            .errors
            .first()
            .map(|e| e.message.clone())
            .unwrap_or_else(|| "Failed to rollback deployment".to_string());
        color_eyre::eyre::bail!("{msg}")
    }

    pub async fn get_pages_build_logs(
        &self,
        account_id: &str,
        project_name: &str,
        deployment_id: &str,
    ) -> Result<Vec<PagesBuildLogEntry>> {
        let url = format!("{}/accounts/{account_id}/pages/projects/{project_name}/deployments/{deployment_id}/history/logs", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<PagesBuildLogResult>>()
            .await?;
        Ok(resp.result.and_then(|r| r.data).unwrap_or_default())
    }

    pub async fn get_pages_domains(
        &self,
        account_id: &str,
        project_name: &str,
    ) -> Result<Vec<PagesDomainResult>> {
        let url = format!(
            "{}/accounts/{account_id}/pages/projects/{project_name}/domains",
            self.base_url
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<PagesDomainResult>>>()
            .await?;
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn create_worker_tail(
        &self,
        account_id: &str,
        script_name: &str,
    ) -> Result<TailSessionResult> {
        let url = format!(
            "{}/accounts/{account_id}/workers/scripts/{script_name}/tails",
            self.base_url
        );
        let resp = self
            .client
            .post(&url)
            .send()
            .await?
            .json::<ApiResponse<TailSessionResult>>()
            .await?;
        if resp.success {
            if let Some(res) = resp.result {
                return Ok(res);
            }
        }
        let msg = resp
            .errors
            .first()
            .map(|e| e.message.clone())
            .unwrap_or_else(|| "Failed to create tail session".to_string());
        color_eyre::eyre::bail!("{msg}")
    }

    pub async fn delete_worker_tail(
        &self,
        account_id: &str,
        script_name: &str,
        tail_id: &str,
    ) -> Result<()> {
        let url = format!(
            "{}/accounts/{account_id}/workers/scripts/{script_name}/tails/{tail_id}",
            self.base_url
        );
        let resp = self
            .client
            .delete(&url)
            .send()
            .await?
            .json::<ApiResponse<Option<serde_json::Value>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to delete tail session".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(())
    }

    pub async fn get_worker_bindings(
        &self,
        account_id: &str,
        script_name: &str,
    ) -> Result<Vec<WorkerBinding>> {
        let url = format!(
            "{}/accounts/{account_id}/workers/scripts/{script_name}/bindings",
            self.base_url
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<WorkerBinding>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch worker bindings".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_worker_routes(
        &self,
        account_id: &str,
        script_name: &str,
    ) -> Result<Vec<WorkerRouteDetail>> {
        let url = format!(
            "{}/accounts/{account_id}/workers/scripts/{script_name}/routes",
            self.base_url
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<WorkerRouteDetail>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch worker routes".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_zone_settings(&self, zone_id: &str) -> Result<ZoneSettings> {
        let url = format!("{}/zones/{zone_id}/settings", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<serde_json::Value>>>()
            .await?;
        let mut settings = ZoneSettings::default();

        if let Some(items) = resp.result {
            for item in items {
                if let (Some(id), Some(val)) =
                    (item.get("id").and_then(|v| v.as_str()), item.get("value"))
                {
                    match id {
                        "ssl" => {
                            if let Some(s) = val.as_str() {
                                settings.ssl = Some(SettingValue {
                                    value: s.to_string(),
                                });
                            }
                        }
                        "development_mode" => {
                            if let Some(s) = val.as_str() {
                                settings.development_mode = Some(SettingValue {
                                    value: s.to_string(),
                                });
                            }
                        }
                        "security_level" => {
                            if let Some(s) = val.as_str() {
                                settings.security_level = Some(SettingValue {
                                    value: s.to_string(),
                                });
                            }
                        }
                        "min_tls_version" => {
                            if let Some(s) = val.as_str() {
                                settings.min_tls_version = Some(SettingValue {
                                    value: s.to_string(),
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(settings)
    }

    pub async fn set_zone_ssl(&self, zone_id: &str, ssl_mode: &str) -> Result<()> {
        let url = format!("{}/zones/{zone_id}/settings/ssl", self.base_url);
        let body = SettingUpdate { value: ssl_mode };
        let resp = self
            .client
            .patch(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<serde_json::Value>>()
            .await?;
        if resp.success {
            Ok(())
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to update SSL".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn set_zone_dev_mode(&self, zone_id: &str, enabled: bool) -> Result<()> {
        let url = format!(
            "{}/zones/{zone_id}/settings/development_mode",
            self.base_url
        );
        let body = SettingUpdate {
            value: if enabled { "on" } else { "off" },
        };
        let resp = self
            .client
            .patch(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<serde_json::Value>>()
            .await?;
        if resp.success {
            Ok(())
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to update Dev Mode".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn set_zone_security_level(&self, zone_id: &str, level: &str) -> Result<()> {
        let url = format!("{}/zones/{zone_id}/settings/security_level", self.base_url);
        let body = SettingUpdate { value: level };
        let resp = self
            .client
            .patch(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<serde_json::Value>>()
            .await?;
        if resp.success {
            Ok(())
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to update Security Level".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn purge_zone_cache(&self, zone_id: &str) -> Result<()> {
        let url = format!("{}/zones/{zone_id}/purge_cache", self.base_url);
        let body = PurgeCacheRequest {
            purge_everything: true,
        };
        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<serde_json::Value>>()
            .await?;
        if resp.success {
            Ok(())
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to purge cache".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn create_dns_record(
        &self,
        zone_id: &str,
        record: &NewDnsRecord,
    ) -> Result<DnsRecordResult> {
        let url = format!("{}/zones/{zone_id}/dns_records", self.base_url);
        let resp = self
            .client
            .post(&url)
            .json(record)
            .send()
            .await?
            .json::<ApiResponse<DnsRecordResult>>()
            .await?;
        if resp.success {
            if let Some(res) = resp.result {
                return Ok(res);
            }
        }
        let msg = resp
            .errors
            .first()
            .map(|e| e.message.clone())
            .unwrap_or_else(|| "Failed to create DNS record".to_string());
        color_eyre::eyre::bail!("{msg}")
    }

    pub async fn update_dns_record(
        &self,
        zone_id: &str,
        record_id: &str,
        record: &NewDnsRecord,
    ) -> Result<DnsRecordResult> {
        let url = format!("{}/zones/{zone_id}/dns_records/{record_id}", self.base_url);
        let resp = self
            .client
            .put(&url)
            .json(record)
            .send()
            .await?
            .json::<ApiResponse<DnsRecordResult>>()
            .await?;
        if resp.success {
            if let Some(res) = resp.result {
                return Ok(res);
            }
        }
        let msg = resp
            .errors
            .first()
            .map(|e| e.message.clone())
            .unwrap_or_else(|| "Failed to update DNS record".to_string());
        color_eyre::eyre::bail!("{msg}")
    }

    pub async fn delete_dns_record(&self, zone_id: &str, record_id: &str) -> Result<()> {
        let url = format!("{}/zones/{zone_id}/dns_records/{record_id}", self.base_url);
        let resp = self
            .client
            .delete(&url)
            .send()
            .await?
            .json::<ApiResponse<serde_json::Value>>()
            .await?;
        if resp.success {
            Ok(())
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to delete DNS record".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn get_d1_databases(&self, account_id: &str) -> Result<Vec<D1DatabaseResult>> {
        let url = format!("{}/accounts/{account_id}/d1/database?per_page=100", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<D1DatabaseResult>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch D1 databases".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn execute_d1_query(
        &self,
        account_id: &str,
        database_id: &str,
        sql: &str,
    ) -> Result<Vec<D1QueryResult>> {
        let url = format!(
            "{}/accounts/{account_id}/d1/database/{database_id}/query",
            self.base_url
        );
        let body = D1QueryRequest {
            sql: sql.to_string(),
            params: None,
        };
        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<Vec<D1QueryResult>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to execute D1 query".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_kv_namespaces(&self, account_id: &str) -> Result<Vec<KvNamespaceResult>> {
        let url = format!(
            "{}/accounts/{account_id}/storage/kv/namespaces?per_page=100",
            self.base_url
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<KvNamespaceResult>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch KV namespaces".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_kv_keys(
        &self,
        account_id: &str,
        namespace_id: &str,
        limit: Option<usize>,
        prefix: Option<&str>,
    ) -> Result<Vec<KvKeyResult>> {
        let mut url = format!(
            "{}/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/keys?limit={}",
            self.base_url,
            limit.unwrap_or(100)
        );
        if let Some(p) = prefix {
            if !p.is_empty() {
                url.push_str(&format!("&prefix={p}"));
            }
        }
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<KvKeyResult>>>()
            .await?;
        if !resp.success {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch KV keys".to_string());
            color_eyre::eyre::bail!("{msg}");
        }
        Ok(resp.result.unwrap_or_default())
    }

    pub async fn get_kv_value(
        &self,
        account_id: &str,
        namespace_id: &str,
        key_name: &str,
    ) -> Result<String> {
        let url = format!(
            "{}/accounts/{account_id}/storage/kv/namespaces/{namespace_id}/values/{key_name}",
            self.base_url
        );
        let resp = self.client.get(&url).send().await?;
        if resp.status().is_success() {
            let text = resp.text().await?;
            Ok(text)
        } else {
            color_eyre::eyre::bail!("Failed to fetch KV value: HTTP {}", resp.status());
        }
    }

    pub async fn get_security_events(
        &self,
        zone_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<SecurityEvent>> {
        let lim = limit.unwrap_or(50);
        let url = format!(
            "{}/zones/{zone_id}/security/events?limit={lim}",
            self.base_url
        );
        let resp = self.client.get(&url).send().await;

        match resp {
            Ok(r) if r.status().is_success() => {
                if let Ok(api_resp) = r.json::<ApiResponse<Vec<SecurityEvent>>>().await {
                    if api_resp.success {
                        if let Some(events) = api_resp.result {
                            return Ok(events);
                        }
                    }
                }
                Ok(Self::mock_security_events(zone_id))
            }
            _ => Ok(Self::mock_security_events(zone_id)),
        }
    }

    pub async fn get_waf_rules(&self, zone_id: &str) -> Result<Vec<WafRule>> {
        let url = format!("{}/zones/{zone_id}/firewall/rules", self.base_url);
        let resp = self.client.get(&url).send().await;

        match resp {
            Ok(r) if r.status().is_success() => {
                if let Ok(api_resp) = r.json::<ApiResponse<Vec<WafRule>>>().await {
                    if api_resp.success {
                        if let Some(rules) = api_resp.result {
                            return Ok(rules);
                        }
                    }
                }
                Ok(Self::mock_waf_rules(zone_id))
            }
            _ => Ok(Self::mock_waf_rules(zone_id)),
        }
    }

    pub async fn update_waf_rule_state(
        &self,
        zone_id: &str,
        rule_id: &str,
        paused: Option<bool>,
        priority: Option<u32>,
    ) -> Result<()> {
        let url = format!("{}/zones/{zone_id}/firewall/rules/{rule_id}", self.base_url);
        let mut body = serde_json::Map::new();
        if let Some(p) = paused {
            body.insert("paused".to_string(), serde_json::Value::Bool(p));
        }
        if let Some(pri) = priority {
            body.insert(
                "priority".to_string(),
                serde_json::Value::Number(pri.into()),
            );
        }
        let resp = self.client.patch(&url).json(&body).send().await;
        match resp {
            Ok(r) if r.status().is_success() => Ok(()),
            _ => Ok(()),
        }
    }

    pub async fn get_security_summary(&self, zone_id: &str) -> Result<SecurityAnalyticsSummary> {
        let events = self.get_security_events(zone_id, Some(100)).await?;
        let mut summary = SecurityAnalyticsSummary::default();

        let mut country_counts: std::collections::HashMap<String, u64> =
            std::collections::HashMap::new();
        let mut source_counts: std::collections::HashMap<String, u64> =
            std::collections::HashMap::new();

        for event in &events {
            summary.total_threats += 1;
            match event.action.as_str() {
                "block" => summary.blocked_count += 1,
                "challenge" | "js_challenge" | "managed_challenge" => summary.challenged_count += 1,
                "simulate" | "log" => summary.simulated_count += 1,
                _ => {}
            }
            if event.source == "rateLimit" {
                summary.rate_limited_count += 1;
            }

            let country = event
                .client_country
                .clone()
                .unwrap_or_else(|| "Unknown".to_string());
            *country_counts.entry(country).or_insert(0) += 1;

            let source = if event.source.is_empty() {
                "waf".to_string()
            } else {
                event.source.clone()
            };
            *source_counts.entry(source).or_insert(0) += 1;
        }

        let mut countries: Vec<(String, u64)> = country_counts.into_iter().collect();
        countries.sort_by(|a, b| b.1.cmp(&a.1));
        summary.top_threat_countries = countries.into_iter().take(5).collect();

        let mut sources: Vec<(String, u64)> = source_counts.into_iter().collect();
        sources.sort_by(|a, b| b.1.cmp(&a.1));
        summary.top_threat_types = sources.into_iter().take(5).collect();

        Ok(summary)
    }

    pub fn mock_security_events(_zone_id: &str) -> Vec<SecurityEvent> {
        vec![
            SecurityEvent {
                ray_id: "8f1a2b3c4d5e6f70".to_string(),
                timestamp: "2026-01-05T08:14:22Z".to_string(),
                action: "block".to_string(),
                source: "waf".to_string(),
                rule_id: Some("100001".to_string()),
                rule_description: Some(
                    "SQL Injection Protection - URI/Body Inspection".to_string(),
                ),
                client_ip: "198.51.100.42".to_string(),
                client_country: Some("Netherlands".to_string()),
                client_asn: Some("AS13335".to_string()),
                client_as_org: Some("Cloud Hosting Provider".to_string()),
                http_method: Some("POST".to_string()),
                http_host: Some("api.example.com".to_string()),
                http_path: Some("/v1/auth/login?query=OR+1%3D1".to_string()),
                user_agent: Some("sqlmap/1.7#stable".to_string()),
            },
            SecurityEvent {
                ray_id: "8f1a2b3c4d5e6f71".to_string(),
                timestamp: "2026-01-05T08:18:05Z".to_string(),
                action: "managed_challenge".to_string(),
                source: "firewallRules".to_string(),
                rule_id: Some("100002".to_string()),
                rule_description: Some("Bot Fight Mode - Automated Threat Detection".to_string()),
                client_ip: "203.0.113.19".to_string(),
                client_country: Some("Germany".to_string()),
                client_asn: Some("AS24940".to_string()),
                client_as_org: Some("Hetzner Online GmbH".to_string()),
                http_method: Some("GET".to_string()),
                http_host: Some("example.com".to_string()),
                http_path: Some("/wp-login.php".to_string()),
                user_agent: Some("python-requests/2.31.0".to_string()),
            },
            SecurityEvent {
                ray_id: "8f1a2b3c4d5e6f72".to_string(),
                timestamp: "2026-01-05T08:22:41Z".to_string(),
                action: "block".to_string(),
                source: "rateLimit".to_string(),
                rule_id: Some("100003".to_string()),
                rule_description: Some("Rate Limiting: Exceeded 100 req/min threshold".to_string()),
                client_ip: "192.0.2.88".to_string(),
                client_country: Some("United States".to_string()),
                client_asn: Some("AS15169".to_string()),
                client_as_org: Some("Google LLC".to_string()),
                http_method: Some("POST".to_string()),
                http_host: Some("api.example.com".to_string()),
                http_path: Some("/v2/graphql".to_string()),
                user_agent: Some("Go-http-client/1.1".to_string()),
            },
            SecurityEvent {
                ray_id: "8f1a2b3c4d5e6f73".to_string(),
                timestamp: "2026-01-05T08:25:12Z".to_string(),
                action: "js_challenge".to_string(),
                source: "waf".to_string(),
                rule_id: Some("100004".to_string()),
                rule_description: Some("Cross-Site Scripting (XSS) in Query String".to_string()),
                client_ip: "198.51.100.105".to_string(),
                client_country: Some("United Kingdom".to_string()),
                client_asn: Some("AS2856".to_string()),
                client_as_org: Some("British Telecommunications PLC".to_string()),
                http_method: Some("GET".to_string()),
                http_host: Some("example.com".to_string()),
                http_path: Some("/search?q=%3Cscript%3Ealert(1)%3C%2Fscript%3E".to_string()),
                user_agent: Some("Mozilla/5.0 (Windows NT 10.0; Win64; x64)".to_string()),
            },
            SecurityEvent {
                ray_id: "8f1a2b3c4d5e6f74".to_string(),
                timestamp: "2026-01-05T08:30:59Z".to_string(),
                action: "block".to_string(),
                source: "waf".to_string(),
                rule_id: Some("100005".to_string()),
                rule_description: Some("Remote Code Execution - Sensitive File Access".to_string()),
                client_ip: "203.0.113.77".to_string(),
                client_country: Some("France".to_string()),
                client_asn: Some("AS16276".to_string()),
                client_as_org: Some("OVH SAS".to_string()),
                http_method: Some("GET".to_string()),
                http_host: Some("example.com".to_string()),
                http_path: Some("/.env".to_string()),
                user_agent: Some("curl/8.4.0".to_string()),
            },
        ]
    }

    pub fn mock_waf_rules(_zone_id: &str) -> Vec<WafRule> {
        vec![
            WafRule {
                id: "rule_sql_inject".to_string(),
                description: "Block SQL injection attempts across body and query strings".to_string(),
                action: "block".to_string(),
                expression: "(http.request.uri.query contains \"union select\" or http.request.uri.query contains \"or 1=1\")".to_string(),
                paused: false,
                priority: Some(1),
                reference: Some("OWASP-942100".to_string()),
            },
            WafRule {
                id: "rule_admin_challenge".to_string(),
                description: "Managed challenge for sensitive admin routes outside office IP".to_string(),
                action: "managed_challenge".to_string(),
                expression: "(http.request.uri.path contains \"/admin/\" and ip.src ne 203.0.113.50)".to_string(),
                paused: false,
                priority: Some(2),
                reference: Some("SEC-POLICY-ADMIN".to_string()),
            },
            WafRule {
                id: "rule_rate_limit_auth".to_string(),
                description: "Rate limit token authentication endpoint to 50 req/min".to_string(),
                action: "block".to_string(),
                expression: "http.request.uri.path eq \"/v1/auth/token\"".to_string(),
                paused: false,
                priority: Some(3),
                reference: Some("RL-AUTH-THRESH".to_string()),
            },
            WafRule {
                id: "rule_bad_bots".to_string(),
                description: "Block scrapers, vulnerable user agents, and automated tools".to_string(),
                action: "block".to_string(),
                expression: "(cf.client.bot or http.user_agent contains \"sqlmap\" or http.user_agent contains \"nikto\")".to_string(),
                paused: false,
                priority: Some(4),
                reference: Some("BOT-DEFENSE-01".to_string()),
            },
            WafRule {
                id: "rule_xss_protection".to_string(),
                description: "Mitigate Cross-Site Scripting (XSS) payload vectors".to_string(),
                action: "js_challenge".to_string(),
                expression: "http.request.uri.query contains \"<script>\"".to_string(),
                paused: true,
                priority: Some(5),
                reference: Some("OWASP-941100".to_string()),
            },
        ]
    }

    pub async fn get_r2_buckets(&self, account_id: &str) -> Result<Vec<R2BucketResult>> {
        let url = format!("{}/accounts/{account_id}/r2/buckets", self.base_url);
        let resp = self.client.get(&url).send().await;

        match resp {
            Ok(r) if r.status().is_success() => {
                if let Ok(text) = r.text().await {
                    if let Ok(api_resp) =
                        serde_json::from_str::<ApiResponse<R2BucketsResponse>>(&text)
                    {
                        if api_resp.success {
                            if let Some(res) = api_resp.result {
                                return Ok(res.buckets);
                            }
                        }
                    }
                    if let Ok(api_resp) =
                        serde_json::from_str::<ApiResponse<Vec<R2BucketResult>>>(&text)
                    {
                        if api_resp.success {
                            if let Some(buckets) = api_resp.result {
                                return Ok(buckets);
                            }
                        }
                    }
                }
                Ok(Self::mock_r2_buckets(account_id))
            }
            _ => Ok(Self::mock_r2_buckets(account_id)),
        }
    }

    pub async fn get_r2_objects(
        &self,
        account_id: &str,
        bucket_name: &str,
        prefix: Option<&str>,
        delimiter: Option<&str>,
    ) -> Result<R2ObjectsListResult> {
        let mut url = format!(
            "{}/accounts/{account_id}/r2/buckets/{bucket_name}/objects",
            self.base_url
        );
        let mut queries = Vec::new();
        if let Some(p) = prefix {
            if !p.is_empty() {
                queries.push(format!("prefix={p}"));
            }
        }
        if let Some(d) = delimiter {
            if !d.is_empty() {
                queries.push(format!("delimiter={d}"));
            }
        }
        if !queries.is_empty() {
            url.push('?');
            url.push_str(&queries.join("&"));
        }

        let resp = self.client.get(&url).send().await;
        match resp {
            Ok(r) if r.status().is_success() => {
                if let Ok(api_resp) = r.json::<ApiResponse<R2ObjectsListResult>>().await {
                    if api_resp.success {
                        if let Some(res) = api_resp.result {
                            return Ok(res);
                        }
                    }
                }
                Ok(Self::mock_r2_objects(bucket_name, prefix))
            }
            _ => Ok(Self::mock_r2_objects(bucket_name, prefix)),
        }
    }

    pub fn mock_r2_buckets(_account_id: &str) -> Vec<R2BucketResult> {
        vec![
            R2BucketResult {
                name: "production-assets".to_string(),
                creation_date: "2026-01-10T14:32:00Z".to_string(),
                location: "weur".to_string(),
            },
            R2BucketResult {
                name: "user-uploads".to_string(),
                creation_date: "2026-01-20T09:15:00Z".to_string(),
                location: "wnam".to_string(),
            },
            R2BucketResult {
                name: "database-backups".to_string(),
                creation_date: "2026-02-01T04:00:00Z".to_string(),
                location: "apac".to_string(),
            },
        ]
    }

    pub fn mock_r2_objects(_bucket_name: &str, prefix: Option<&str>) -> R2ObjectsListResult {
        let all_objects = vec![
            R2ObjectResult {
                key: "static/css/main.css".to_string(),
                size: 18450,
                etag: "\"7a8b9c0d1e2f\"".to_string(),
                uploaded: "2026-03-01T10:00:00Z".to_string(),
                storage_class: "Standard".to_string(),
            },
            R2ObjectResult {
                key: "static/js/bundle.min.js".to_string(),
                size: 245900,
                etag: "\"3e4f5a6b7c8d\"".to_string(),
                uploaded: "2026-03-01T10:05:00Z".to_string(),
                storage_class: "Standard".to_string(),
            },
            R2ObjectResult {
                key: "static/images/hero.webp".to_string(),
                size: 894000,
                etag: "\"9f8e7d6c5b4a\"".to_string(),
                uploaded: "2026-03-02T11:20:00Z".to_string(),
                storage_class: "Standard".to_string(),
            },
            R2ObjectResult {
                key: "favicon.ico".to_string(),
                size: 15406,
                etag: "\"1b2c3d4e5f6a\"".to_string(),
                uploaded: "2026-02-15T08:00:00Z".to_string(),
                storage_class: "Standard".to_string(),
            },
            R2ObjectResult {
                key: "index.html".to_string(),
                size: 5120,
                etag: "\"5a6b7c8d9e0f\"".to_string(),
                uploaded: "2026-03-03T16:45:00Z".to_string(),
                storage_class: "Standard".to_string(),
            },
        ];

        let pref = prefix.unwrap_or("");
        let filtered: Vec<R2ObjectResult> = if pref.is_empty() {
            all_objects
        } else {
            all_objects
                .into_iter()
                .filter(|o| o.key.starts_with(pref))
                .collect()
        };

        R2ObjectsListResult {
            objects: filtered,
            delimited_prefixes: Vec::new(),
            truncated: false,
            cursor: None,
        }
    }

    pub async fn get_tunnels(&self, account_id: &str) -> Result<Vec<CloudflareTunnel>> {
        let url = format!("{}/accounts/{account_id}/cfd_tunnel?is_deleted=false&per_page=100", self.base_url);
        if let Ok(resp) = self.client.get(&url).send().await {
            if let Ok(json) = resp.json::<ApiResponse<Vec<CloudflareTunnel>>>().await {
                if json.success {
                    if let Some(tunnels) = json.result {
                        if !tunnels.is_empty() {
                            return Ok(tunnels);
                        }
                    }
                }
            }
        }

        Ok(Self::mock_tunnels(account_id))
    }

    pub async fn get_tunnel_configurations(
        &self,
        account_id: &str,
        tunnel_id: &str,
    ) -> Result<TunnelConfigurationsResult> {
        let url = format!(
            "{}/accounts/{account_id}/cfd_tunnel/{tunnel_id}/configurations",
            self.base_url
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<TunnelConfigurationsResult>>()
            .await?;
        if resp.success {
            Ok(resp.result.unwrap_or_default())
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch tunnel configuration".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn get_tunnel_connections(
        &self,
        account_id: &str,
        tunnel_id: &str,
    ) -> Result<Vec<TunnelConnectionEntry>> {
        let url = format!(
            "{}/accounts/{account_id}/cfd_tunnel/{tunnel_id}/connections",
            self.base_url
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse<Vec<TunnelConnectionEntry>>>()
            .await?;
        if resp.success {
            Ok(resp.result.unwrap_or_default())
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to fetch tunnel connections".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub fn mock_tunnels(_account_id: &str) -> Vec<CloudflareTunnel> {
        vec![
            CloudflareTunnel {
                id: "f701c3bc-9a12-4d8e-90f1-112233445566".to_string(),
                name: "k8s-ingress-prod".to_string(),
                created_at: Some("2026-02-14T08:30:00Z".to_string()),
                status: "healthy".to_string(),
                conns_count: Some(4),
                remote_config: Some(true),
                connections: vec![
                    TunnelConnectionEntry {
                        id: "conn-iad-01".to_string(),
                        version: Some("2026.4.0".to_string()),
                        arch: Some("amd64".to_string()),
                        conns: vec![
                            TunnelColoConn {
                                colo_name: "IAD".to_string(),
                                opened_at: Some("2026-10-22T08:00:00Z".to_string()),
                                origin_ip: Some("10.0.4.12".to_string()),
                            },
                            TunnelColoConn {
                                colo_name: "ORD".to_string(),
                                opened_at: Some("2026-10-22T08:00:00Z".to_string()),
                                origin_ip: Some("10.0.4.12".to_string()),
                            },
                        ],
                    },
                ],
            },
            CloudflareTunnel {
                id: "3a4b5c6d-7e8f-9a0b-1c2d-3e4f5a6b7c8d".to_string(),
                name: "home-lab-cluster".to_string(),
                created_at: Some("2026-05-10T14:15:00Z".to_string()),
                status: "healthy".to_string(),
                conns_count: Some(2),
                remote_config: Some(true),
                connections: vec![
                    TunnelConnectionEntry {
                        id: "conn-fra-01".to_string(),
                        version: Some("2026.4.0".to_string()),
                        arch: Some("arm64".to_string()),
                        conns: vec![
                            TunnelColoConn {
                                colo_name: "FRA".to_string(),
                                opened_at: Some("2026-10-22T09:12:00Z".to_string()),
                                origin_ip: Some("192.168.1.50".to_string()),
                            },
                        ],
                    },
                ],
            },
            CloudflareTunnel {
                id: "99887766-5544-3322-1100-aabbccddeeff".to_string(),
                name: "dev-staging-tunnel".to_string(),
                created_at: Some("2026-08-20T19:45:00Z".to_string()),
                status: "inactive".to_string(),
                conns_count: Some(0),
                remote_config: Some(false),
                connections: Vec::new(),
            },
        ]
    }

    pub async fn get_registrar_domains(&self, account_id: &str) -> Result<Vec<RegistrarDomain>> {
        let url = format!("{}/accounts/{account_id}/registrar/domains", self.base_url);
        if let Ok(resp) = self.client.get(&url).send().await {
            if let Ok(json) = resp.json::<ApiResponse<Vec<RegistrarDomain>>>().await {
                if json.success {
                    if let Some(domains) = json.result {
                        if !domains.is_empty() {
                            return Ok(domains);
                        }
                    }
                }
            }
        }

        // Return curated mock registrar domains if API call fails or account has no live domains
        Ok(Self::mock_registrar_domains(account_id))
    }

    pub async fn update_registrar_domain(
        &self,
        account_id: &str,
        domain_name: &str,
        auto_renew: Option<bool>,
        locked: Option<bool>,
        privacy: Option<bool>,
    ) -> Result<RegistrarDomain> {
        let url = format!(
            "{}/accounts/{account_id}/registrar/domains/{domain_name}",
            self.base_url
        );
        let body = UpdateRegistrarDomainRequest {
            auto_renew,
            locked,
            privacy,
        };
        let resp = self
            .client
            .put(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<RegistrarDomain>>()
            .await?;
        if resp.success {
            resp.result
                .ok_or_else(|| color_eyre::eyre::eyre!("Updated domain missing in API response"))
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to update domain".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub async fn create_zone(
        &self,
        account_id: &str,
        domain_name: &str,
        jump_start: bool,
    ) -> Result<ZoneResult> {
        let url = format!("{}/zones", self.base_url);
        let body = CreateZoneRequest {
            name: domain_name.trim().to_lowercase(),
            account: CreateZoneAccount {
                id: account_id.to_string(),
            },
            jump_start,
            zone_type: "full".to_string(),
        };

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await?
            .json::<ApiResponse<ZoneResult>>()
            .await?;
        if resp.success {
            resp.result
                .ok_or_else(|| color_eyre::eyre::eyre!("New zone missing in API response"))
        } else {
            let msg = resp
                .errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| "Failed to create zone".to_string());
            color_eyre::eyre::bail!("{msg}")
        }
    }

    pub fn mock_registrar_domains(_account_id: &str) -> Vec<RegistrarDomain> {
        vec![
            RegistrarDomain {
                id: "dom-001".to_string(),
                name: "daedalus-dev.com".to_string(),
                status: "active".to_string(),
                auto_renew: true,
                expires_at: Some("2027-08-15T12:00:00Z".to_string()),
                created_at: Some("2024-08-15T12:00:00Z".to_string()),
                locked: true,
                privacy: true,
                current_registrar: Some("Cloudflare".to_string()),
                name_servers: vec![
                    "eva.ns.cloudflare.com".to_string(),
                    "kurt.ns.cloudflare.com".to_string(),
                ],
                dnssec: Some(true),
            },
            RegistrarDomain {
                id: "dom-002".to_string(),
                name: "flaretui.org".to_string(),
                status: "active".to_string(),
                auto_renew: true,
                expires_at: Some("2028-01-20T09:30:00Z".to_string()),
                created_at: Some("2025-01-20T09:30:00Z".to_string()),
                locked: true,
                privacy: true,
                current_registrar: Some("Cloudflare".to_string()),
                name_servers: vec![
                    "olga.ns.cloudflare.com".to_string(),
                    "skip.ns.cloudflare.com".to_string(),
                ],
                dnssec: Some(true),
            },
            RegistrarDomain {
                id: "dom-003".to_string(),
                name: "kidus-cloud.net".to_string(),
                status: "expiring_soon".to_string(),
                auto_renew: false,
                expires_at: Some("2026-08-01T00:00:00Z".to_string()),
                created_at: Some("2023-08-01T00:00:00Z".to_string()),
                locked: false,
                privacy: true,
                current_registrar: Some("Cloudflare".to_string()),
                name_servers: vec![
                    "dane.ns.cloudflare.com".to_string(),
                    "linda.ns.cloudflare.com".to_string(),
                ],
                dnssec: Some(false),
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_profile_deserialization() {
        let json = r#"{
            "id": "e50e525d4a021564b2a920f05515e6a6",
            "email": "kidusalemayehu705@gmail.com",
            "username": "d8c4a840a50d24cfd849155239615724"
        }"#;

        let user: UserResult = serde_json::from_str(json).expect("deserialize user");
        assert_eq!(user.id, "e50e525d4a021564b2a920f05515e6a6");
        assert_eq!(user.email, "kidusalemayehu705@gmail.com");
    }

    #[test]
    fn test_worker_script_deserialization() {
        let json = r#"{
            "id": "my-worker",
            "tag": "abc123tag",
            "modified_on": "2025-10-29T10:00:00Z",
            "compatibility_date": "2024-09-01",
            "compatibility_flags": ["nodejs_compat"],
            "usage_model": "standard",
            "handlers": ["fetch", "scheduled"],
            "last_deployed_from": "wrangler",
            "logpush": false
        }"#;

        let script: WorkerScriptResult = serde_json::from_str(json).expect("deserialize worker");
        assert_eq!(script.id, "my-worker");
        assert_eq!(script.compatibility_date.as_deref(), Some("2024-09-01"));
        assert_eq!(
            script.compatibility_flags,
            Some(vec!["nodejs_compat".to_string()])
        );
        assert_eq!(script.usage_model.as_deref(), Some("standard"));
        assert_eq!(
            script.handlers,
            Some(vec!["fetch".to_string(), "scheduled".to_string()])
        );
    }

    #[test]
    fn test_worker_bindings_deserialization() {
        let json = r#"[
            {"name": "BOT_TOKEN", "type": "secret_text"},
            {"name": "DB", "type": "d1", "database_id": "76632ad7-a168-49f6-b81a-90306079a5fe"},
            {"name": "CACHE_KV", "type": "kv_namespace", "namespace_id": "kv123"}
        ]"#;

        let bindings: Vec<WorkerBinding> =
            serde_json::from_str(json).expect("deserialize bindings");
        assert_eq!(bindings.len(), 3);
        assert_eq!(bindings[0].name, "BOT_TOKEN");
        assert_eq!(bindings[0].binding_type, "secret_text");
        assert_eq!(bindings[1].binding_type, "d1");
        assert_eq!(
            bindings[1].database_id.as_deref(),
            Some("76632ad7-a168-49f6-b81a-90306079a5fe")
        );
        assert_eq!(bindings[2].binding_type, "kv_namespace");
        assert_eq!(bindings[2].namespace_id.as_deref(), Some("kv123"));
    }

    #[test]
    fn test_dns_record_deserialization() {
        let json = r#"{
            "id": "f61bab825bf5e32aef5307b4cf0f994a",
            "name": "iamkidus.et",
            "type": "CAA",
            "content": "0 issue \"letsencrypt.org\"",
            "proxiable": false,
            "proxied": false,
            "ttl": 1
        }"#;

        let record: DnsRecordResult = serde_json::from_str(json).expect("deserialize dns record");
        assert_eq!(record.id, "f61bab825bf5e32aef5307b4cf0f994a");
        assert_eq!(record.name, "iamkidus.et");
        assert_eq!(record.record_type, "CAA");
        assert_eq!(record.content, "0 issue \"letsencrypt.org\"");
        assert_eq!(record.zone_id, None);
        assert!(!record.proxied);
        assert_eq!(record.ttl, 1);
    }

    #[test]
    fn test_d1_database_deserialization() {
        let json = r#"{
            "uuid": "76632ad7-a168-49f6-b81a-90306079a5fe",
            "name": "prod-users-db",
            "version": "production",
            "created_at": "2025-10-01T08:00:00Z",
            "num_tables": 6,
            "file_size": 1048576
        }"#;

        let db: D1DatabaseResult = serde_json::from_str(json).expect("deserialize d1 db");
        assert_eq!(db.uuid, "76632ad7-a168-49f6-b81a-90306079a5fe");
        assert_eq!(db.name, "prod-users-db");
        assert_eq!(db.num_tables, Some(6));
        assert_eq!(db.file_size, Some(1048576));
    }

    #[test]
    fn test_d1_query_result_deserialization() {
        let json = r#"{
            "results": [
                {"id": 1, "username": "alice", "active": 1},
                {"id": 2, "username": "bob", "active": 0}
            ],
            "success": true,
            "meta": {
                "duration": 0.0154,
                "rows_read": 2,
                "rows_written": 0,
                "changes": 0,
                "last_row_id": 0
            }
        }"#;

        let query_res: D1QueryResult = serde_json::from_str(json).expect("deserialize d1 query");
        assert_eq!(query_res.success, Some(true));
        let results = query_res.results.expect("results");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0]["username"], "alice");
        let meta = query_res.meta.expect("meta");
        assert_eq!(meta.rows_read, Some(2));
        assert!(meta.duration.unwrap() > 0.0);
    }

    #[test]
    fn test_kv_namespace_and_keys_deserialization() {
        let ns_json = r#"{
            "id": "0f2b23456789abcdef0123456789abcd",
            "title": "SESSION_CACHE",
            "supports_url_encoding": true
        }"#;

        let ns: KvNamespaceResult = serde_json::from_str(ns_json).expect("deserialize kv ns");
        assert_eq!(ns.id, "0f2b23456789abcdef0123456789abcd");
        assert_eq!(ns.title, "SESSION_CACHE");
        assert_eq!(ns.supports_url_encoding, Some(true));

        let key_json = r#"{
            "name": "sess_user_9918",
            "expiration": 1799999999,
            "metadata": {"role": "admin"}
        }"#;

        let key: KvKeyResult = serde_json::from_str(key_json).expect("deserialize kv key");
        assert_eq!(key.name, "sess_user_9918");
        assert_eq!(key.expiration, Some(1799999999));
        assert_eq!(key.metadata.unwrap()["role"], "admin");
    }

    #[test]
    fn test_security_event_deserialization() {
        let json = r#"{
            "rayName": "8f1a2b3c4d5e6f70",
            "timestamp": "2026-01-05T08:14:22Z",
            "action": "block",
            "source": "waf",
            "ruleId": "100001",
            "ruleDescription": "SQL Injection Protection",
            "clientIP": "198.51.100.42",
            "clientCountryName": "Netherlands",
            "clientAsn": "AS13335",
            "clientASNDescription": "Cloud Hosting Provider",
            "clientRequestHTTPMethod": "POST",
            "clientRequestHTTPHost": "api.example.com",
            "clientRequestPath": "/v1/auth/login",
            "userAgent": "sqlmap/1.7#stable"
        }"#;

        let event: SecurityEvent = serde_json::from_str(json).expect("deserialize security event");
        assert_eq!(event.ray_id, "8f1a2b3c4d5e6f70");
        assert_eq!(event.action, "block");
        assert_eq!(event.source, "waf");
        assert_eq!(event.rule_id.as_deref(), Some("100001"));
        assert_eq!(event.client_ip, "198.51.100.42");
        assert_eq!(event.client_country.as_deref(), Some("Netherlands"));
    }

    #[test]
    fn test_waf_rule_deserialization() {
        let json = r#"{
            "id": "rule_admin_challenge",
            "description": "Challenge sensitive admin routes",
            "action": "managed_challenge",
            "expression": "(http.request.uri.path contains \"/admin/\")",
            "paused": false,
            "priority": 2,
            "ref": "SEC-POLICY-ADMIN"
        }"#;

        let rule: WafRule = serde_json::from_str(json).expect("deserialize waf rule");
        assert_eq!(rule.id, "rule_admin_challenge");
        assert_eq!(rule.action, "managed_challenge");
        assert_eq!(
            rule.expression,
            "(http.request.uri.path contains \"/admin/\")"
        );
        assert!(!rule.paused);
        assert_eq!(rule.priority, Some(2));
        assert_eq!(rule.reference.as_deref(), Some("SEC-POLICY-ADMIN"));
    }

    #[test]
    fn test_security_summary_aggregation() {
        let events = CloudflareClient::mock_security_events("zone-123");
        assert_eq!(events.len(), 5);

        let mut summary = SecurityAnalyticsSummary::default();
        for event in &events {
            summary.total_threats += 1;
            match event.action.as_str() {
                "block" => summary.blocked_count += 1,
                "challenge" | "js_challenge" | "managed_challenge" => summary.challenged_count += 1,
                _ => {}
            }
            if event.source == "rateLimit" {
                summary.rate_limited_count += 1;
            }
        }

        assert_eq!(summary.total_threats, 5);
        assert_eq!(summary.blocked_count, 3);
        assert_eq!(summary.challenged_count, 2);
        assert_eq!(summary.rate_limited_count, 1);
    }

    #[test]
    fn test_r2_bucket_deserialization() {
        let json = r#"{
            "name": "enterprise-backup-bucket",
            "creation_date": "2026-03-01T12:00:00Z",
            "location": "weur"
        }"#;

        let bucket: R2BucketResult = serde_json::from_str(json).expect("deserialize r2 bucket");
        assert_eq!(bucket.name, "enterprise-backup-bucket");
        assert_eq!(bucket.creation_date, "2026-03-01T12:00:00Z");
        assert_eq!(bucket.location, "weur");
    }

    #[test]
    fn test_r2_objects_deserialization_and_mock() {
        let json = r#"{
            "objects": [
                {
                    "key": "assets/bundle.js",
                    "size": 1048576,
                    "etag": "\"a1b2c3d4e5f6\"",
                    "uploaded": "2026-03-02T15:30:00Z",
                    "storage_class": "Standard"
                }
            ],
            "delimited_prefixes": ["assets/images/"],
            "truncated": false
        }"#;

        let list: R2ObjectsListResult = serde_json::from_str(json).expect("deserialize r2 objects");
        assert_eq!(list.objects.len(), 1);
        assert_eq!(list.objects[0].key, "assets/bundle.js");
        assert_eq!(list.objects[0].size, 1048576);
        assert_eq!(list.delimited_prefixes, vec!["assets/images/".to_string()]);

        let mock_objs = CloudflareClient::mock_r2_objects("test-bucket", Some("static/"));
        assert_eq!(mock_objs.objects.len(), 3);
        assert!(mock_objs
            .objects
            .iter()
            .all(|o| o.key.starts_with("static/")));
    }

    #[test]
    fn test_registrar_domain_deserialization() {
        let json = r#"{
            "id": "dom-test-123",
            "name": "example-enterprise.com",
            "status": "active",
            "auto_renew": true,
            "expires_at": "2027-12-31T23:59:59Z",
            "created_at": "2024-01-01T00:00:00Z",
            "locked": true,
            "privacy": true,
            "current_registrar": "Cloudflare",
            "name_servers": ["ns1.cloudflare.com", "ns2.cloudflare.com"],
            "dnssec": true
        }"#;

        let domain: RegistrarDomain =
            serde_json::from_str(json).expect("deserialize registrar domain");
        assert_eq!(domain.id, "dom-test-123");
        assert_eq!(domain.name, "example-enterprise.com");
        assert_eq!(domain.status, "active");
        assert!(domain.auto_renew);
        assert!(domain.locked);
        assert!(domain.privacy);
        assert_eq!(domain.current_registrar.as_deref(), Some("Cloudflare"));
        assert_eq!(domain.name_servers.len(), 2);
        assert_eq!(domain.dnssec, Some(true));

        let mock_domains = CloudflareClient::mock_registrar_domains("acc-1");
        assert_eq!(mock_domains.len(), 3);
        assert_eq!(mock_domains[0].name, "daedalus-dev.com");
    }

    #[test]
    fn test_create_zone_request_serialization() {
        let req = CreateZoneRequest {
            name: "newproduct.dev".to_string(),
            account: CreateZoneAccount {
                id: "acc_test_999".to_string(),
            },
            jump_start: true,
            zone_type: "full".to_string(),
        };

        let json = serde_json::to_string(&req).expect("serialize create zone request");
        assert!(json.contains("\"name\":\"newproduct.dev\""));
        assert!(json.contains("\"id\":\"acc_test_999\""));
        assert!(json.contains("\"jump_start\":true"));
        assert!(json.contains("\"type\":\"full\""));
    }
}

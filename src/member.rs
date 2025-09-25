use serde::{Deserialize, Serialize};

// http + Bearer token 认证 + json body可以得到群成员列表
pub async fn get_member_list(
    client: &reqwest::Client,
    api_url: &str,
    token: &str,
    group_id: &str,
) -> Result<GetMemberResponse, reqwest::Error> {
    let request_body = GetMemberRequest {
        group_id: group_id.to_string(),
        no_cache: false,
    };

    let response = client
        .post(api_url)
        .bearer_auth(token)
        .json(&request_body)
        .send()
        .await?;

    let response_body = response.json::<GetMemberResponse>().await?;
    Ok(response_body)
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberRequest {
    #[serde(rename = "group_id")]
    pub group_id: String,
    #[serde(rename = "no_cache")]
    pub no_cache: bool,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetMemberResponse {
    pub status: String,
    pub retcode: i64,
    pub data: Vec<Daum>,
    pub message: String,
    pub wording: String,
    pub echo: String,
    pub stream: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Daum {
    #[serde(rename = "group_id")]
    pub group_id: i64,
    #[serde(rename = "user_id")]
    pub user_id: i64,
    pub nickname: String,
    pub card: String,
    pub sex: String,
    pub age: i64,
    pub area: String,
    pub level: String,
    #[serde(rename = "qq_level")]
    pub qq_level: i64,
    #[serde(rename = "join_time")]
    pub join_time: i64,
    #[serde(rename = "last_sent_time")]
    pub last_sent_time: i64,
    #[serde(rename = "title_expire_time")]
    pub title_expire_time: i64,
    pub unfriendly: bool,
    #[serde(rename = "card_changeable")]
    pub card_changeable: bool,
    #[serde(rename = "is_robot")]
    pub is_robot: bool,
    #[serde(rename = "shut_up_timestamp")]
    pub shut_up_timestamp: i64,
    pub role: String,
    pub title: String,
}

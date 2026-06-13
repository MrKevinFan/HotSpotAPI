use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;
use super::h;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::post_value("https://pbaccess.video.qq.com/trpc.vector_layout.page_view.PageService/getCard?video_appid=3000010&vversion_platform=2", Some(h(&[("Referer", "https://v.qq.com/")])), Some(json!({
        "page_params": {
            "rank_channel_id": "100113",
            "rank_name": "HotSearch",
            "rank_page_size": "30",
            "tab_mvl_sub_mod_id": "792ac_19e77Sub_1b2",
            "tab_name": "热搜榜",
            "tab_type": "hot_rank",
            "tab_vl_data_src": "f5200deb4596bbf3",
            "page_id": "scms_shake",
            "page_type": "scms_shake",
            "source_key": "",
            "tag_id": "",
            "tag_type": "",
            "new_mark_label_enabled": "1",
        },
        "page_context": {
            "page_index": "1",
        },
        "flip_info": {
            "page_strategy_id": "",
            "page_module_id": "792ac_19e77",
            "module_strategy_id": {},
            "sub_module_id": "20251106065177",
            "flip_params": {
                "folding_screen_show_num": "",
                "is_mvl": "1",
                "mvl_strategy_info": "{\"default_strategy_id\":\"06755800b45b49238582a6fa1ad0f5c5\",\"default_version\":\"3836\",\"hit_page_uuid\":\"b5080d97dc694a5fb50eb9e7c99326ac\",\"hit_tab_info\":null,\"gray_status_info\":null,\"bypass_to_un_exp_id\":\"\"}",
                "mvl_sub_mod_id": "20251106065177",
                "pad_post_show_num": "",
                "pad_pro_post_show_num": "",
                "pad_pro_small_hor_pic_display_num": "",
                "pad_small_hor_pic_display_num": "",
                "page_id": "scms_shake",
                "page_num": "0",
                "page_type": "scms_shake",
                "post_show_num": "",
                "shake_size": "",
                "small_hor_pic_display_num": "",
                "source_key": "100113",
                "un_policy_id": "06755800b45b49238582a6fa1ad0f5c5",
                "un_strategy_id": "06755800b45b49238582a6fa1ad0f5c5",
            },
            "relace_children_key": [],
        },
    }))).await?;
    let items = r["data"]["card"]["children_list"]["list"]["cards"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let vid = match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": vid, "title": v["params"]["title"].as_str().unwrap_or(""), "desc": v["params"]["sub_title"].as_str().unwrap_or(""), "timestamp": v["params"]["publish_date"].as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok().map(|dt| dt.timestamp_millis())), "url": format!("https://v.qq.com/x/cover/{}.html", vid), "mobileUrl": format!("https://v.qq.com/x/cover/{}.html", vid)})
    }).collect();
    Ok(list)
}

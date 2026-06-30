use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::LazyLock;

use crate::error::AppResult;

pub fn h(items: &[(&str, &str)]) -> HashMap<String, String> {
    items.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

pub mod weibo;
pub mod wechat;
pub mod zhihu;
pub mod zhihu_daily;
pub mod bilibili;
pub mod juejin;
pub mod douyin;
pub mod toutiao;
pub mod baidu;
pub mod baijiahao;
pub mod qiehao;
pub mod dayuhao;
pub mod wangyihao;
pub mod sohuhao;
pub mod qqkandian;
pub mod dongfanghao;
pub mod xinlangkandian;
pub mod dafenghao;
pub mod miaopaihao;
pub mod tengxunshipin;
pub mod sohushipin;
pub mod xiguashipin;

pub mod thepaper;
pub mod thirty_six_kr;
pub mod github;
pub mod ithome;
pub mod ithome_xijiayi;
pub mod tieba;
pub mod csdn;
pub mod acfun;
pub mod ngabbs;
pub mod hupu;
pub mod huxiu;
pub mod sspai;
pub mod douban_movie;
pub mod dgtle;
pub mod gameres;
pub mod geekpark;
pub mod genshin;
pub mod honkai;
pub mod starrail;
pub mod miyoushe;
pub mod guokr;
pub mod hellogithub;
pub mod history;
pub mod ifanr;
pub mod jianshu;
pub mod lol;
pub mod newsmth;
pub mod producthunt;
pub mod qq_news;
pub mod sina;
pub mod sina_news;
pub mod weatheralarm;
pub mod weread;
pub mod yystv;
pub mod fifty_one_cto;
pub mod fifty_two_pojie;

pub mod freebuf;
pub mod wallstreetcn;
pub mod wallstreetcn_news;
pub mod wallstreetcn_hot;
pub mod douban;

pub mod cankaoxiaoxi;
pub mod aihot;
pub mod ghxi;
pub mod ifeng;
pub mod iqiyi;
pub mod jin10;
pub mod tencent;

pub mod nowcoder;
pub mod qqvideo;
pub mod solidot;

type Collector = fn() -> Pin<Box<dyn Future<Output = AppResult<Vec<Value>>> + Send>>;

macro_rules! collector_map {
    ($($name:expr => $module:ident,)*) => {{
        let mut m: HashMap<&'static str, Collector> = HashMap::new();
        $(m.insert($name, || Box::pin($module::collect()));)*
        m
    }};
}

static COLLECTORS: LazyLock<HashMap<&'static str, Collector>> = LazyLock::new(|| {
    collector_map! {
        "weibo" => weibo,
        "wechat" => wechat,
        "zhihu" => zhihu,
        "zhihu_daily" => zhihu_daily,
        "bilibili" => bilibili,
        "juejin" => juejin,
        "douyin" => douyin,
        "toutiao" => toutiao,
        "baidu" => baidu,
        "baijiahao" => baijiahao,
        "qiehao" => qiehao,
        "dayuhao" => dayuhao,
        "wangyihao" => wangyihao,
        "sohuhao" => sohuhao,
        "qqkandian" => qqkandian,
        "dongfanghao" => dongfanghao,
        "xinlangkandian" => xinlangkandian,
        "dafenghao" => dafenghao,
        "miaopaihao" => miaopaihao,
        "tengxunshipin" => tengxunshipin,
        "sohushipin" => sohushipin,
        "xiguashipin" => xiguashipin,

        "thepaper" => thepaper,
        "github" => github,
        "ithome" => ithome,
        "ithome_xijiayi" => ithome_xijiayi,
        "tieba" => tieba,
        "csdn" => csdn,
        "acfun" => acfun,
        "ngabbs" => ngabbs,
        "hupu" => hupu,
        "huxiu" => huxiu,
        "sspai" => sspai,
        "douban_movie" => douban_movie,
        "dgtle" => dgtle,
        "gameres" => gameres,
        "geekpark" => geekpark,
        "genshin" => genshin,
        "honkai" => honkai,
        "starrail" => starrail,
        "miyoushe" => miyoushe,
        "guokr" => guokr,
        "hellogithub" => hellogithub,
        "history" => history,
        "ifanr" => ifanr,
        "jianshu" => jianshu,
        "lol" => lol,
        "newsmth" => newsmth,
        "producthunt" => producthunt,
        "qq_news" => qq_news,
        "sina" => sina,
        "sina_news" => sina_news,
        "weatheralarm" => weatheralarm,
        "weread" => weread,
        "yystv" => yystv,
        "fifty_one_cto" => fifty_one_cto,
        "fifty_two_pojie" => fifty_two_pojie,

        "freebuf" => freebuf,
        "wallstreetcn" => wallstreetcn,
        "wallstreetcn_news" => wallstreetcn_news,
        "wallstreetcn_hot" => wallstreetcn_hot,
        "douban" => douban,

        "cankaoxiaoxi" => cankaoxiaoxi,
        "aihot" => aihot,
        "ghxi" => ghxi,
        "ifeng" => ifeng,
        "iqiyi" => iqiyi,
        "jin10" => jin10,
        "tencent" => tencent,

        "nowcoder" => nowcoder,
        "qqvideo" => qqvideo,
        "solidot" => solidot,
        "36kr" => thirty_six_kr,
    }
});

pub fn get_collector(name: &str) -> Option<Collector> {
    COLLECTORS.get(name).copied()
}

pub fn platform_names() -> Vec<&'static str> {
    COLLECTORS.keys().copied().collect()
}
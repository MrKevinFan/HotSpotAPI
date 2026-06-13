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
pub mod zhihu;
pub mod zhihu_daily;
pub mod bilibili;
pub mod juejin;
pub mod douyin;
pub mod toutiao;
pub mod baidu;

pub mod thepaper;
pub mod thirty_six_kr;
pub mod github;
pub mod ithome;
pub mod ithome_xijiayi;
pub mod tieba;
pub mod csdn;
pub mod acfun;
pub mod smzdm;
pub mod ngabbs;
pub mod hupu;
pub mod huxiu;
pub mod sspai;
pub mod douban_movie;
pub mod douban_group;
pub mod coolapk;
pub mod dgtle;
pub mod earthquake;
pub mod gameres;
pub mod geekpark;
pub mod genshin;
pub mod honkai;
pub mod starrail;
pub mod miyoushe;
pub mod guokr;
pub mod hackernews;
pub mod hellogithub;
pub mod history;
pub mod hostloc;
pub mod ifanr;
pub mod jianshu;
pub mod kuaishou;
pub mod linuxdo;
pub mod lol;
pub mod newsmth;
pub mod nodeseek;
pub mod nytimes;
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
pub mod fastbull;
pub mod douban;

pub mod cankaoxiaoxi;
pub mod aihot;
pub mod ghxi;
pub mod ifeng;
pub mod iqiyi;
pub mod jin10;
pub mod kaopu;
pub mod xueqiu;
pub mod ycombinator;
pub mod zaobao;
pub mod tencent;

pub mod nowcoder;
pub mod mktnews;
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
        "zhihu" => zhihu,
        "zhihu_daily" => zhihu_daily,
        "bilibili" => bilibili,
        "juejin" => juejin,
        "douyin" => douyin,
        "toutiao" => toutiao,
        "baidu" => baidu,

        "thepaper" => thepaper,
        "github" => github,
        "ithome" => ithome,
        "ithome_xijiayi" => ithome_xijiayi,
        "tieba" => tieba,
        "csdn" => csdn,
        "acfun" => acfun,
        "smzdm" => smzdm,
        "ngabbs" => ngabbs,
        "hupu" => hupu,
        "huxiu" => huxiu,
        "sspai" => sspai,
        "douban_movie" => douban_movie,
        "douban_group" => douban_group,
        "coolapk" => coolapk,
        "dgtle" => dgtle,
        "earthquake" => earthquake,
        "gameres" => gameres,
        "geekpark" => geekpark,
        "genshin" => genshin,
        "honkai" => honkai,
        "starrail" => starrail,
        "miyoushe" => miyoushe,
        "guokr" => guokr,
        "hackernews" => hackernews,
        "hellogithub" => hellogithub,
        "history" => history,
        "hostloc" => hostloc,
        "ifanr" => ifanr,
        "jianshu" => jianshu,
        "kuaishou" => kuaishou,
        "linuxdo" => linuxdo,
        "lol" => lol,
        "newsmth" => newsmth,
        "nodeseek" => nodeseek,
        "nytimes" => nytimes,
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
        "fastbull" => fastbull,
        "douban" => douban,

        "cankaoxiaoxi" => cankaoxiaoxi,
        "aihot" => aihot,
        "ghxi" => ghxi,
        "ifeng" => ifeng,
        "iqiyi" => iqiyi,
        "jin10" => jin10,
        "kaopu" => kaopu,
        "xueqiu" => xueqiu,
        "ycombinator" => ycombinator,
        "zaobao" => zaobao,
        "tencent" => tencent,

        "nowcoder" => nowcoder,
        "mktnews" => mktnews,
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

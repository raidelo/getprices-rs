use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawResponse {
    pub page_props: PageProps,
    #[serde(rename = "__N_SSG")]
    pub n_ssg: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageProps {
    pub monedas: Vec<Moneda>,
    pub enabled: bool,
    pub banks_x_rates: BanksXRates,
    pub legalis_data: LegalisData,
    pub promo_publicidad: PromoPublicidad,
    pub trmi_exchange: TrmiExchange,
    #[serde(rename = "_nextI18Next")]
    pub next_i18_next: NextI18Next,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct BanksXRates {
    pub bpa: Bandec,
    pub bandec: Bandec,
    #[serde(rename = "BANMET|Efectivo")]
    pub banmet_efectivo: Bandec,
    #[serde(rename = "BANMET|Transferencia")]
    pub banmet_transferencia: Bandec,
    #[serde(rename = "CADECA|Casas de cambio")]
    pub cadeca_casas_de_cambio: Bandec,
    #[serde(rename = "CADECA|Hoteles y Aeropuertos")]
    pub cadeca_hoteles_y_aeropuertos: Bandec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Bandec {
    pub fecha: String,
    pub x_rates: Vec<XRate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XRate {
    pub moneda: String,
    pub canje: f64,
    pub recanje: f64,
    pub prev_canje: f64,
    pub prev_recanje: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegalisData {
    pub recent_gazette: RecentGazette,
    #[serde(rename = "recentQA")]
    pub recent_qa: Vec<RecentQa>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentGazette {
    pub id: String,
    pub name: String,
    pub file: String,
    #[serde(rename = "type")]
    pub recent_gazette_type: String,
    pub date: String,
    pub number: i64,
    pub download_count: i64,
    pub normatives: Vec<Normative>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Normative {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub normtype: String,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentQa {
    #[serde(rename = "postOpen")]
    pub post_open: bool,
    pub sticky: bool,
    #[serde(rename = "noHome")]
    pub no_home: bool,
    pub publish_cron: bool,
    pub facebook_crawl: bool,
    pub show_ads: bool,
    pub no_index: bool,
    pub no_page_ads: bool,
    pub desinformacion: String,
    pub firebase_was_notified: bool,
    pub was_published: bool,
    pub full_embed: bool,
    pub publishing_status: Option<serde_json::Value>,
    pub social_media_published: bool,
    pub authors: Vec<Author>,
    pub tags: Vec<Tag>,
    pub categories: Vec<Category>,
    pub comments: Vec<Comment>,
    #[serde(rename = "_id")]
    pub id: Related,
    pub published_at: String,
    #[serde(rename = "oldSlugs")]
    pub old_slugs: String,
    pub publish_at_social: Option<serde_json::Value>,
    pub publish_at: Option<serde_json::Value>,
    pub keyword: String,
    pub original_date: String,
    pub publish_date: String,
    pub excerpt: String,
    pub slug: String,
    pub body: String,
    pub page_title: String,
    pub title: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    pub feature_image: PromoPublicidad,
    pub language: Language,
    pub microsite: Option<serde_json::Value>,
    pub social_image: Option<serde_json::Value>,
    pub translation: Option<serde_json::Value>,
    pub feature_image_alt: String,
    pub feature_image_caption: String,
    pub posts_ratings: Vec<Posts>,
    pub posts_counter: Vec<Posts>,
    #[serde(rename = "id")]
    pub recent_qa_id: Related,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Author {
    pub confirmed: bool,
    pub blocked: bool,
    pub own_page: bool,
    #[serde(rename = "_id")]
    pub id: Related,
    pub username: String,
    pub full_name: String,
    pub email: String,
    pub url: String,
    pub description: String,
    pub provider: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    pub role: String,
    pub avatar: PromoPublicidad,
    #[serde(rename = "id")]
    pub author_id: Related,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Related {
    #[serde(rename = "600c4764929b80000d28456f")]
    The600C4764929B80000D28456F,
    #[serde(rename = "64a49063901123001f3983f5")]
    The64A49063901123001F3983F5,
    #[serde(rename = "65602b11209651001d22e248")]
    The65602B11209651001D22E248,
    #[serde(rename = "65fcbb7a9324f0001d9c8f5f")]
    The65Fcbb7A9324F0001D9C8F5F,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromoPublicidad {
    #[serde(rename = "_id")]
    pub id: String,
    pub name: String,
    pub alternative_text: String,
    pub caption: String,
    pub hash: String,
    pub ext: String,
    pub mime: String,
    pub size: f64,
    pub width: i64,
    pub height: i64,
    pub url: String,
    pub formats: Option<Formats>,
    pub provider: String,
    pub related: Vec<Related>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    #[serde(rename = "id")]
    pub promo_publicidad_id: String,
    #[serde(rename = "provider_metadata")]
    pub provider_metadata: Option<ProviderMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Formats {
    pub thumbnail: Thumbnail,
    pub large: Option<Thumbnail>,
    pub medium: Option<Thumbnail>,
    pub small: Option<Thumbnail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thumbnail {
    pub name: String,
    pub hash: String,
    pub ext: Ext,
    pub mime: Mime,
    pub width: i64,
    pub height: i64,
    pub size: f64,
    pub path: Option<serde_json::Value>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Ext {
    #[serde(rename = ".jpg")]
    Jpg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Mime {
    #[serde(rename = "image/jpeg")]
    ImageJpeg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderMetadata {
    pub public_id: String,
    pub resource_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub resource: bool,
    pub children: Vec<Option<serde_json::Value>>,
    #[serde(rename = "_id")]
    pub id: String,
    pub description: String,
    pub title: String,
    pub slug: String,
    pub published_at: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    pub parent: Option<serde_json::Value>,
    pub categoria_especial: bool,
    #[serde(rename = "Cover")]
    pub cover: Cover,
    pub proyectos_independiente: String,
    #[serde(rename = "id")]
    pub category_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cover {
    #[serde(rename = "_id")]
    pub id: String,
    pub name: String,
    pub hash: String,
    pub ext: Ext,
    pub mime: Mime,
    pub size: f64,
    pub width: i64,
    pub height: i64,
    pub url: String,
    pub formats: Formats,
    pub provider: String,
    pub related: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    pub alternative_text: String,
    pub caption: String,
    #[serde(rename = "id")]
    pub cover_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub blocked: bool,
    pub blocked_thread: bool,
    pub points: i64,
    pub deleted: bool,
    #[serde(rename = "_id")]
    pub id: String,
    pub content: String,
    pub author_id: Option<String>,
    pub author_name: Option<String>,
    pub author_email: Option<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    pub related: Vec<Related>,
    #[serde(rename = "__v")]
    pub v: i64,
    pub thread_of: Option<String>,
    #[serde(rename = "id")]
    pub comment_id: String,
    pub author_user: Option<Related>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Language {
    #[serde(rename = "default")]
    pub language_default: bool,
    #[serde(rename = "_id")]
    pub id: Id,
    pub name: String,
    pub short: String,
    #[serde(rename = "published_at")]
    pub published_at: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    #[serde(rename = "id")]
    pub language_id: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Id {
    #[serde(rename = "5fc66bd13bb648000db118bb")]
    The5Fc66Bd13Bb648000Db118Bb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Posts {
    #[serde(rename = "_id")]
    pub id: String,
    pub date: Option<String>,
    pub count: Option<String>,
    #[serde(rename = "published_at")]
    pub published_at: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    pub language: Option<Id>,
    pub post: Related,
    #[serde(rename = "id")]
    pub posts_id: String,
    pub rate: Option<i64>,
    pub uuid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    #[serde(rename = "_id")]
    pub id: String,
    pub title: String,
    pub slug: String,
    pub description: String,
    #[serde(rename = "published_at")]
    pub published_at: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(rename = "__v")]
    pub v: i64,
    #[serde(rename = "id")]
    pub tag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Moneda {
    pub enabled: bool,
    #[serde(rename = "enabledFormal")]
    pub enabled_formal: bool,
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "Nombre")]
    pub nombre: String,
    pub short_show: String,
    pub short_db: String,
    pub flag_code: String,
    #[serde(rename = "__v")]
    pub v: i64,
    #[serde(rename = "id")]
    pub moneda_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextI18Next {
    #[serde(rename = "initialI18nStore")]
    pub initial_i18_n_store: InitialI18NStore,
    pub initial_locale: String,
    pub ns: Vec<String>,
    pub user_config: Box<UserConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitialI18NStore {
    pub es: Es,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Es {
    pub common: Common,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Common {
    pub menu: Menu,
    pub home: Home,
    pub exchange: Exchange,
    pub about_us: AboutUs,
    pub news: News,
    pub news_promo: NewsPromo,
    pub footer: Footer,
    pub firebase: Firebase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AboutUs {
    pub title: String,
    pub behind: String,
    pub wedo: String,
    pub awards: String,
    pub invitation: String,
    pub style: String,
    pub style_text: String,
    pub contactus: String,
    pub name: String,
    pub error_name_required: String,
    pub email: String,
    pub error_email_required: String,
    pub error_email_invalid: String,
    pub website: String,
    pub message: String,
    pub error_message_required: String,
    pub send_message: String,
    pub sending_message: String,
    pub message_sent_error: String,
    pub message_sent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Exchange {
    pub title: String,
    pub title_mobil: String,
    pub left_btn: String,
    pub center_btn: String,
    pub right_btn: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Firebase {
    pub allow_window_title: String,
    pub allow_window_title_mobile: String,
    pub allow_window_description: String,
    pub allow_window_allow_button: String,
    pub allow_window_not_allow_button: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Footer {
    pub copyright: String,
    pub disclaimer: String,
    pub privacy: String,
    pub ai_policy: String,
    pub map: String,
    pub archive: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Home {
    pub our_apps: String,
    pub coverage_section: String,
    pub indie_projects: String,
    pub most_read: String,
    pub most_commented: String,
    pub et_suggests: String,
    pub opinion: String,
    pub special: String,
    pub show_all: String,
    pub most_liked: String,
    pub least_liked: String,
    pub loading: String,
    pub loading_more_results: String,
    pub load_more: String,
    pub projects: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Menu {
    pub projects: String,
    pub human_rights: String,
    pub cubanos_en_estados_unidos: String,
    pub cubanos_en_usa: String,
    #[serde(rename = "cubanos-en-españa")]
    pub cubanos_en_espaa: String,
    pub exchange_rate: String,
    pub research: String,
    pub videos: String,
    pub economy: String,
    pub home: String,
    pub about_us: String,
    pub society: String,
    pub culture: String,
    pub entrepreneurship: String,
    pub opinion: String,
    pub report: String,
    pub stories: String,
    pub data: String,
    pub multimedia: String,
    pub coverages: String,
    pub megazines: String,
    pub specials: String,
    pub previus_projects: String,
    pub ad_content: String,
    pub et_juridico: String,
    pub desinf_juridicas: String,
    pub de_facto: String,
    pub matraca: String,
    pub historias_al_oido: String,
    pub family_code: String,
    pub shop: String,
    pub search: String,
    pub search_error_lenght: String,
    pub search_error_required: String,
    pub verifications: String,
    pub protestas: String,
    pub cuba_trump: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct News {
    pub rate_this_news: String,
    pub related_news: String,
    pub comments: String,
    pub comments_policy: String,
    pub comments_policy_two: String,
    pub comment: String,
    pub comment_error_required: String,
    pub send_comment_cancel: String,
    pub comment_sent: String,
    pub comment_waiting_moderated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsPromo {
    pub promo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserConfig {
    #[serde(rename = "i18n")]
    pub i18_n: I18N,
    pub fallback_lng: FallbackLng,
    pub locale_path: String,
    #[serde(rename = "default")]
    pub user_config_default: Option<Box<UserConfig>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FallbackLng {
    #[serde(rename = "default")]
    pub fallback_lng_default: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct I18N {
    pub locales: Vec<String>,
    pub default_locale: String,
    pub locale_detection: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrmiExchange {
    pub enabled: bool,
    pub data: Data,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Data {
    pub monedas: Vec<Moneda>,
    pub api: Api,
    pub date: String,
    pub info: Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Api {
    pub statistics: HashMap<String, Statistic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Statistic {
    pub avg: f64,
    pub avg_diff: f64,
    pub count_messages: i64,
    pub count_values: i64,
    pub ema_alpha: f64,
    pub ema_diff: f64,
    pub ema_p_median_diff: f64,
    pub ema_period: i64,
    pub ema_value: f64,
    pub max: f64,
    pub max_diff: i64,
    pub median: f64,
    pub median_diff: f64,
    pub messages: Option<Vec<Option<serde_json::Value>>>,
    pub min: f64,
    pub min_diff: i64,
    pub p_avg: f64,
    pub p_count_messages: i64,
    pub p_count_values: i64,
    pub p_ema_value: f64,
    pub p_max: f64,
    pub p_median: f64,
    pub p_min: f64,
    pub standard_deviation: f64,
    pub tendency: Option<String>,
    pub unstable: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub disclaimer: String,
    pub link: String,
    pub min_messages: i64,
}

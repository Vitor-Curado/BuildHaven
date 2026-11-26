use crate::{
    assets::Assets, constants::locales, models::{Post, PostWithTags, Tag}, navbar::{DOCS, DocItem, THEMES, Theme}, state::AppState,
};
use askama::Template;
use serde_json::Value;
use std::sync::Arc;

#[derive(Clone)]
pub struct PageMetadata {
    pub title: String,
    pub description: String,
    pub canonical_url: String,
    pub locale: String,
    pub favicon: &'static str,
    pub json_ld: Vec<Value>,
}

#[derive(Clone)]
pub struct OpenGraphMetadata {
    pub title: String,
    pub description: String,
    pub image: Option<String>,
    pub locale: String,
    pub og_type: &'static str,
}

#[derive(Clone)]
pub struct Stuff {
    pub assets: Arc<Assets>,
    pub themes: &'static [Theme],
    pub docs: &'static [DocItem],
}

#[derive(Clone)]
pub struct BaseTemplateContext {
    pub page: PageMetadata,
    pub stuff: Stuff,
    pub open_graph: OpenGraphMetadata,
}

impl BaseTemplateContext {
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        canonical_url: String,
        favicon: &'static str,
        assets: Arc<Assets>,
        docs: &'static [DocItem],
        locale: &'static str,
    ) -> Self {
        let title = title.into();
        let description = description.into();

        let page = PageMetadata {
            title: title.clone(),
            description: description.clone(),
            canonical_url,
            locale: locale.into(),
            favicon,
            json_ld: Vec::new(),
        };

        let open_graph = OpenGraphMetadata {
            title,
            description,
            image: None,
            locale: locale.into(),
            og_type: "website",
        };

        let stuff = Stuff {
            assets,
            themes: THEMES,
            docs,
        };

        Self {
            page,
            open_graph,
            stuff,
        }
    }

    pub fn build_base_context(
        state: &AppState,
        title: impl Into<String>,
        description: impl Into<String>,
        canonical_path: &str,
        favicon: &'static str,
    ) -> BaseTemplateContext {
        let origin = state.config.app.public_base_url.trim_end_matches('/');
        let canonical_url = format!("{origin}{canonical_path}");

        BaseTemplateContext::new(
            title,
            description,
            canonical_url,
            favicon,
            state.assets.clone(),
            DOCS,
            locales::ENGLISH,
        )
    }
}

#[derive(Template)]
#[template(path = "pages/login.html")]
pub struct LoginTemplate {
    pub base: BaseTemplateContext,
}

#[derive(Template)]
#[template(path = "pages/index.html")]
pub struct IndexTemplate {
    pub base: BaseTemplateContext,
    pub postsWithTags: Vec<PostWithTags>,
}

#[derive(Template)]
#[template(path = "pages/blog-post.html", escape = "none")]
pub struct BlogPostTemplate {
    pub base: BaseTemplateContext,
    pub post: Post,
    pub content_html: String,
}

#[derive(Template)]
#[template(path = "pages/tags.html")]
pub struct TagsTemplate {
    pub base: BaseTemplateContext,
    pub tags: Vec<Tag>,
}

// SSG templates

#[derive(Template)]
#[template(path = "pages/docs.html", escape = "none")]
pub struct DocsTemplate {
    pub base: BaseTemplateContext,
    pub title: &'static str,
    pub content_html: String,
}

#[derive(Template)]
#[template(path = "pages/contact.html")]
pub struct ContactTemplate {
    pub base: BaseTemplateContext,
}

// Admin-related

#[derive(Template)]
#[template(path = "pages/admin.html")]
pub struct AdminTemplate {
    pub base: BaseTemplateContext,
}

#[derive(Template)]
#[template(path = "pages/admin/posts.html")]
pub struct AdminPostsTemplate {
    pub base: BaseTemplateContext,
    pub posts: Vec<Post>,
}

#[derive(Template)]
#[template(path = "pages/admin/post_new.html")]
pub struct AdminNewPostTemplate {
    pub base: BaseTemplateContext,
}

#[derive(Template)]
#[template(path = "pages/admin/post_edit.html")]
pub struct AdminEditPostTemplate {
    pub base: BaseTemplateContext,
    pub post: Post,
}

//! 同じアプリ (9 要件) を Rune で書いた物。部品は rune-kit の既定のまま使う。
mod logic;

use logic::{Errors, Repo};
use rune::{Align, AppSpec, Cx, El, TextEdit, Tx, col, row, text};
use rune_kit::*;
use std::borrow::Cow;

struct State {
    dark: bool,
    tab: usize,
    all: Vec<Repo>,
    query: TextEdit,
    lang: ComboboxState,
    lang_pick: Option<String>,
    table: TableState,
    detail: Option<usize>,
    name: TextEdit,
    form_lang: ComboboxState,
    form_lang_pick: Option<String>,
    url: TextEdit,
    date: DateFieldState,
    errors: Errors,
    toast: Option<bool>,
}

impl Default for State {
    fn default() -> Self {
        let all = logic::load();
        let mut s = State {
            dark: false, tab: 0, all, query: TextEdit::default(),
            lang: ComboboxState::default(), lang_pick: None, table: TableState::new(), detail: None,
            name: TextEdit::default(), form_lang: ComboboxState::default(), form_lang_pick: None,
            url: TextEdit::default(), date: DateFieldState::default(), errors: Errors::default(), toast: None,
        };
        s.table.set_sort("stars", SortDir::Descending);
        s
    }
}

impl State {
    /// 絞り込みと並べ替えの後の行。20 件なので、使うたびに作る。
    fn rows(&self) -> Vec<Repo> {
        let (key, dir) = self.table.sort().unwrap_or(("stars", SortDir::Descending));
        logic::sort_repos(logic::filter_repos(&self.all, &self.query.text, self.lang_pick.as_deref()), key, dir == SortDir::Descending)
    }

    fn submit(&mut self) {
        self.errors = logic::validate(&self.name.text, self.form_lang_pick.is_some(), &self.url.text, self.date.value().is_some());
        self.toast = Some(!self.errors.any());
    }
}

fn languages(s: &State, with_all: bool) -> Vec<ComboboxOption> {
    let all = with_all.then(|| ComboboxOption::new("*", "すべて"));
    all.into_iter().chain(logic::languages_of(&s.all).into_iter().map(|l| ComboboxOption::new(l.clone(), l))).collect()
}

/// 見える見出しを付けた欄 (コンボボックスと日付の label は読み上げ用で、画面には出ない)
fn labeled(k: &Kit, label: &'static str, field: El) -> El {
    col().gap(6.0).child(text(label).font(k.ty.small).color(k.c.text_muted)).child(field)
}

fn list_tab(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let search = TextField::new("キーワード", &s.query)
        .placeholder("リポジトリ名や説明で絞り込む")
        .on_edit(|s: &mut State| &mut s.query)
        .build(k)
        .key("search");
    let lang = Combobox::new("language", &s.lang, &languages(s, true), |s: &mut State| &mut s.lang)
        .label("言語")
        .placeholder("言語を選ぶ")
        .empty_message("該当する言語がありません")
        .current(Some(s.lang_pick.as_deref().unwrap_or("*")))
        .on_choose(|s: &mut State, id, _| s.lang_pick = (id != "*").then(|| id.to_owned()))
        .build(k, layer);
    let table = Table::new(
        |s: &State| &s.table,
        |s: &mut State| &mut s.table,
        |s: &State| s.rows().len(),
        |s: &State, i| Cow::Owned(s.rows()[i].full_name.clone()),
    )
    .name("一覧")
    .column(TableColumn::new("fullName", "リポジトリ").flex(1.0).sortable())
    .column(TableColumn::new("language", "言語").width(160.0).sortable())
    .column(TableColumn::new("stars", "スター数").width(140.0).align(Align::End).sortable())
    .cell(|s: &State, i, c| match c {
        "language" => Cell::text(s.rows()[i].language.clone()),
        "stars" => Cell::text(logic::format_stars(s.rows()[i].stars)),
        _ => Cell::text(s.rows()[i].full_name.clone()),
    })
    .on_open(|s: &mut State, id, _| s.detail = s.all.iter().position(|r| r.full_name == id))
    .build(s, k);
    let summary = format!("{} 件中 {} 件を表示", s.all.len(), s.rows().len());
    col().w_full().gap(16.0)
        .child(row().gap(16.0).items_end().child(search.grow(1.0)).child(labeled(k, "言語", lang)))
        .child(text(summary).font(k.ty.small).color(k.c.text_muted))
        .child(table.h(640.0))
}

fn ja_dates() -> DateLabels {
    DateLabels::new()
        .months(["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"])
        .weekdays_short(["日", "月", "火", "水", "木", "金", "土"])
}

fn form_tab(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let error = |e: Option<&'static str>| text(e.unwrap_or_default()).font(k.ty.small).color(k.c.danger.fg);
    let mut name = TextField::new("リポジトリ名", &s.name).placeholder("owner/repo").on_edit(|s: &mut State| &mut s.name);
    if let Some(e) = s.errors.name { name = name.error(e); }
    let mut url = TextField::new("URL", &s.url).on_edit(|s: &mut State| &mut s.url);
    if let Some(e) = s.errors.url { url = url.error(e); }
    let lang = Combobox::new("form-language", &s.form_lang, &languages(s, false), |s: &mut State| &mut s.form_lang)
        .label("言語")
        .placeholder("言語を選ぶ")
        .empty_message("該当する言語がありません")
        .current(s.form_lang_pick.as_deref())
        .on_choose(|s: &mut State, id, _| s.form_lang_pick = Some(id.to_owned()))
        .build(k, layer);
    let date = DateField::new(&s.date).label("登録日").labels(ja_dates()).on_edit(|s: &mut State| &mut s.date).build(k, layer);
    col().w_full().max_w(560.0).gap(16.0)
        .child(text("リポジトリを登録").font(rune::tok::type_::TITLE).color(k.c.text_base))
        .child(name.build(k).key("name"))
        .child(labeled(k, "言語", lang)).child(error(s.errors.language))
        .child(url.build(k).key("url"))
        .child(labeled(k, "登録日", date)).child(error(s.errors.date))
        .child(Button::new("登録する").variant(ButtonVariant::Submit).on_press(|s: &mut State| s.submit()).build(k))
}

fn detail_dialog(s: &State, k: &Kit, layer: &mut Vec<El>) {
    let close = |s: &mut State| s.detail = None;
    let mut d = Dialog::new("detail", "リポジトリの詳細").body_padded(true).fit().open(s.detail.is_some()).on_close(close);
    if let Some(r) = s.detail.map(|i| &s.all[i]) {
        d = d.child(text(r.full_name.clone()).font(rune::tok::type_::TITLE).color(k.c.text_base))
            .child(text(r.description.clone()).font(k.ty.body).color(k.c.text_base).wrap())
            .child(text(format!("{} / {}", r.language, logic::format_stars(r.stars))).color(k.c.text_muted));
    }
    d.child(Button::new("閉じる").on_press(close).build(k)).build(k, layer);
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = &Kit::neutral(s.dark);
    let mut layer = Vec::new();
    let theme = Button::new(if s.dark { "ライトモードに切り替え" } else { "ダークモードに切り替え" }).on_press(|s: &mut State| s.dark = !s.dark).build(k);
    let tabs = SegmentedControl::new(&["一覧", "登録"], Some(s.tab)).label("画面").as_tabs()
        .on_pick(|s: &mut State, i: usize, _: &mut Tx| s.tab = i).build(k).key("tabs");
    let body = if s.tab == 0 { list_tab(s, k, &mut layer) } else { form_tab(s, k, &mut layer) };
    detail_dialog(s, k, &mut layer);
    if let Some(ok) = s.toast {
        let t = Toast::new("result", if ok { "登録しました" } else { "入力内容を確認してください" }).closable().build(k);
        layer.push(ToastRegion::new().toast(t).build(k));
    }
    let head = row().w_full().gap(16.0)
        .child(col().grow(1.0).gap(4.0)
            .child(text("OSS リポジトリ検索").font(rune::tok::type_::TITLE).color(k.c.text_base))
            .child(text("20 件の固定データから探す").font(k.ty.small).color(k.c.text_muted)))
        .child(theme);
    col().w_full().h_full().fill(k.c.page).padding(32.0).gap(20.0).child(head).child(tabs).child(body).children(layer)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    rune::run(AppSpec::<State> {
        scenes: &[("form", |s| s.tab = 1), ("dark", |s| s.dark = true)],
        ..AppSpec::new("OSS リポジトリ検索", (1280.0, 900.0), State::default, view)
    });
}

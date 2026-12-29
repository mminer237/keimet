mod bible;

use bible::Bible;
use cursive::Cursive;
use cursive::views::{LinearLayout, ListView, NamedView, OnEventView, SelectView, ScrollView, TextView, ResizedView};
use cursive::event::{Event, EventResult, EventTrigger, Key, MouseEvent};
use cursive::theme::{BaseColor, Color, ColorStyle, PaletteStyle, StyleType};
use cursive::direction::Direction;
use cursive::view::{CannotFocus, View, ViewWrapper};
use cursive::Printer;
use rust_i18n::t;
rust_i18n::i18n!("locales");
use std::sync::Arc;

fn main() {
	let mut siv = cursive::default();
	siv.add_global_callback('q', |s| s.quit());
	siv.load_toml(include_str!("../assets/theme.toml")).unwrap();

	let bible = Arc::new(Bible::new("kjv-red".to_string()));

	siv.add_layer(
		LinearLayout::horizontal()
			.child(build_selector(&bible))
			.child(build_text_view(&bible, "Genesis", 0)),
	);

	let b = Arc::clone(&bible);
	siv.find_name::<SelectView>("book_view").unwrap().set_on_select(move |s, book| {
		rebuild_chapter_selector(s, &b, book);
		rebuild_text_view(s, &b, book, 0);
	});

	siv.find_name::<SelectView>("chapter_view").unwrap().set_on_select(move |s, chapter| {
		let book = s.find_name::<SelectView>("book_view").unwrap().selection().unwrap().clone();
		rebuild_text_view(s, &bible, &book, chapter.parse::<usize>().unwrap() - 1);
	});

	siv.run();
}

fn build_selector(bible: &Bible) -> LinearLayout {
	let mut book_view = SelectView::new();
	book_view.add_all_str(bible.books.iter().map(|x| x.name.clone()));
	book_view.set_autojump(true);

	let chapter_view = build_chapter_selector(bible, &get_book_name(&book_view));

	let named_book_view = NamedView::new("book_view", book_view);
	let named_chapter_view = NamedView::new("chapter_view", chapter_view);
	return LinearLayout::horizontal()
		.child(ScrollView::new(named_book_view))
		.child(ResizedView::with_min_width(5, ScrollView::new(ResizedView::with_max_width(3, named_chapter_view))));
}

fn get_book_name(book_view: &SelectView) -> String { book_view.selection().unwrap().to_string() }

fn fill_chapters(chapter_view: &mut SelectView<String>, bible: &Bible, book_name: &str) {
	let book_number = bible.books.iter().position(|x| x.name == book_name).unwrap();
	chapter_view.clear();
	chapter_view.add_all_str(bible.books[book_number].chapters.iter().map(|x| x.number.to_string()));
}

fn build_chapter_selector(bible: &Bible, book_name: &str) -> SelectView<String> {
	let mut chapter_view = SelectView::new();
	fill_chapters(&mut chapter_view, bible, book_name);
	return chapter_view;
}

fn rebuild_chapter_selector(siv: &mut Cursive, bible: &Bible, book_name: &str) {
	let mut chapter_view = siv.find_name::<SelectView<String>>("chapter_view").unwrap();
	fill_chapters(&mut chapter_view, bible, book_name);
	chapter_view.set_selection(0);
}

fn build_text_view(bible: &Bible, book_name: &str, chapter_number: usize) -> ResizedView<ScrollView<OnEventView<NamedView<ListView>>>> {
	let mut list = ListView::new();
	set_verses(&mut list, bible, book_name, chapter_number);
	let list = OnEventView::new(NamedView::new("text_view", list)).on_pre_event_inner(EventTrigger::mouse(), |_, e| match e {
		Event::Mouse { event: MouseEvent::WheelUp | MouseEvent::WheelDown, .. } => Some(EventResult::Ignored),
		_ => None,
	});
	ResizedView::with_full_screen(ScrollView::new(list))
}

fn rebuild_text_view(siv: &mut Cursive, bible: &Bible, book_name: &str, chapter_number: usize) {
	let mut text_view = siv.find_name::<ListView>("text_view").unwrap();
	set_verses(&mut text_view, bible, book_name, chapter_number);
}

fn set_verses(view: &mut ListView, bible: &Bible, book_name: &str, chapter_number: usize) {
	view.clear();
	let book_number = bible.books.iter().position(|x| x.name == book_name).unwrap();
	bible.books[book_number].chapters[chapter_number].verses.iter().for_each(|x| {
		let mut styled_text = cursive::utils::markup::ansi::parse(format!("{} {}", x.number, x.text));
		for span in styled_text.spans_attr_mut() {
			if span.attr.color.front == Color::TerminalDefault.into() {
				span.attr.color.front = cursive::theme::ColorType::InheritParent;
			}
		}
		view.add_child("", Verse::new(styled_text));
	});
}

struct Verse {
	view: TextView,
	checked: bool,
}

impl Verse {
	fn new(content: cursive::utils::markup::StyledString) -> Self {
		Self { view: TextView::new(content), checked: false }
	}
}

impl ViewWrapper for Verse {
	cursive::wrap_impl!(self.view: TextView);

	fn wrap_take_focus(&mut self, _: Direction) -> Result<EventResult, CannotFocus> {
		Ok(EventResult::Consumed(None))
	}

	fn wrap_on_event(&mut self, event: Event) -> EventResult {
		match event {
			Event::Char(' ') | Event::Key(Key::Enter) => {
				self.checked = !self.checked;
				EventResult::Consumed(None)
			}
			_ => EventResult::Ignored,
		}
	}

	fn wrap_draw(&self, printer: &Printer) {
		let style: StyleType = if printer.focused {
			PaletteStyle::Highlight.into()
		}
		else if self.checked {
			ColorStyle::back(Color::Dark(BaseColor::Blue)).into()
		}
		else {
			self.view.draw(printer);
			return;
		};
		printer.with_style(style, |p| {
			for y in 0..p.size.y {
				p.print_hline((0, y), p.size.x, " ");
			}
			self.view.draw(p);
		});
	}
}

use adw::{gtk, prelude::*};
use std::{cell::{Cell, RefCell}, rc::Rc};
use lectern::model::{Content, Dimensions, Element, Rect};

#[derive(Clone)]
pub struct Inspector {
    pub appearances:gtk::Button,
    pub snapping:gtk::CheckButton,
    pub objects:gtk::DropDown,
    pub object_ids:Rc<RefCell<Vec<String>>>,
    object_labels:Rc<RefCell<Vec<String>>>,
    pub reference:Rc<Cell<lectern::editor::ReferencePoint>>,
    pub reference_buttons:[gtk::ToggleButton;9],
    current_rect:Rc<Cell<Option<Rect>>>,
    pub inline_tools: gtk::Box,
    pub inline_format: Vec<(gtk::Button,String)>,
    pub inline_alignment: gtk::DropDown,
    pub finish_inline: gtk::Button,
    pub cancel_inline: gtk::Button,
    pub rich_panel: gtk::CheckButton,
    pub code_font: gtk::FontDialogButton,
    pub alignment: gtk::DropDown,
    pub text_preset:gtk::DropDown,
    pub reset_text_preset:gtk::Button,
    reset_style:Rc<Cell<bool>>,
    dimensions: Dimensions,
    rect_display: Rc<RefCell<[String; 4]>>,
    rect_values: Rc<Cell<[f64; 4]>>,
    pub root: gtk::Box,
    pub pending: Rc<Cell<bool>>,
    pub revision: Rc<Cell<u64>>,
    pub(crate) syncing: Rc<Cell<bool>>,
    pub error: gtk::Label,
    pub position_error:gtk::Label,
    pub label: gtk::Label,
    pub fields: gtk::Box,
    pub rect: [gtk::SpinButton; 4],
    pub text: gtk::TextView,
    pub text_fields: gtk::Box,
    pub math_fields: gtk::Box,
    pub latex: gtk::TextView,
    pub caption: gtk::Entry,
    pub panel: gtk::CheckButton,
    pub appearance: gtk::Box,
    pub font: gtk::SpinButton,
    pub presentation_font: gtk::FontDialogButton,
    pub default_code_font:gtk::FontDialogButton,
    pub family: gtk::FontDialogButton,
    pub inherit_font: gtk::CheckButton,
    pub paint: crate::color_control::ColorControl,
    pub preview_video: gtk::Button,
    pub color: gtk::Entry,
    pub color_picker: gtk::ColorDialogButton,
    pub delete: gtk::Button,
    pub add: gtk::Button,
    pub add_equation: gtk::Button,
    pub add_figure: gtk::Button,
    pub add_html:gtk::Button,
    pub interact_html:gtk::Button,
    pub add_video: gtk::Button,
    pub video_fields: gtk::Box,
    pub video_placement: gtk::DropDown,
    pub video_loop: gtk::CheckButton,
    pub video_muted: gtk::CheckButton,
    pub video_hint: gtk::Label,
    pub figure_fields: gtk::Box,
    pub source_details:gtk::MenuButton,
    pub figure_source: gtk::Label,
    pub figure_status: gtk::Label,
    pub relink: gtk::Button,
    pub make_copy: gtk::Button,
    pub fit_figure: gtk::Button,
    pub macros: gtk::Button,
    pub citations:gtk::Button,
    pub template: gtk::Button,
    pub palette: gtk::Button,
    pub sections: gtk::Button,
    pub section: gtk::Button,
    pub add_slide: gtk::Button,
    pub layers: [gtk::Button; 4],
}
impl Inspector {
    pub fn new(dimensions: Dimensions) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
        root.add_css_class("inspector-content");
        let keys=gtk::EventControllerKey::new();keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak=root.downgrade();
        keys.connect_key_pressed(move |_,key,_,_| {
            if key==gtk::gdk::Key::Escape {if let Some(root)=weak.upgrade(){if let Some(surface)=root.root(){surface.set_focus(None::<&gtk::Widget>);}}return adw::glib::Propagation::Stop;}
            adw::glib::Propagation::Proceed
        });root.add_controller(keys);
        let blank=gtk::GestureClick::new();blank.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak=root.downgrade();
        blank.connect_pressed(move |_,_,x,y| {
            let Some(root)=weak.upgrade() else{return;};
            let mut target=root.pick(x,y,gtk::PickFlags::DEFAULT);
            while let Some(widget)=target {
                if widget==root {if let Some(surface)=root.root(){surface.set_focus(None::<&gtk::Widget>);}break;}
                if widget.is_focusable() || widget.is::<gtk::Editable>() || widget.is::<gtk::TextView>() || widget.is::<gtk::Button>() || widget.is::<gtk::CheckButton>() || widget.is::<gtk::DropDown>() || widget.is::<gtk::MenuButton>() || widget.is::<gtk::FontDialogButton>() {break;}
                target=widget.parent();
            }
        });root.add_controller(blank);
        let defaults_title = gtk::Label::new(Some("Defaults")); defaults_title.set_xalign(0.0);
        defaults_title.add_css_class("heading"); root.append(&defaults_title);
        let presentation_font = gtk::FontDialogButton::new(Some(gtk::FontDialog::new()));
        presentation_font.set_level(gtk::FontLevel::Family);
        presentation_font.set_tooltip_text(Some("Default font for text boxes without a font override"));
        let text_default_label=gtk::Label::new(Some("Text font"));text_default_label.set_xalign(0.0);root.append(&text_default_label);
        root.append(&presentation_font);
        let code_default_label=gtk::Label::new(Some("Monospace font"));code_default_label.set_xalign(0.0);root.append(&code_default_label);
        let default_code_font=mono_picker();default_code_font.set_tooltip_text(Some("Default font for inline code and code blocks in objects using default fonts"));root.append(&default_code_font);
        let macros = gtk::Button::with_label("Math macros");
        let citations=gtk::Button::with_label("Citations");
        let palette = gtk::Button::with_label("Theme"); root.append(&palette);
        let template = gtk::Button::with_label("Template"); root.append(&template);
        let sections = gtk::Button::with_label("Sections");
        let create_title = gtk::Label::new(Some("Create")); create_title.set_xalign(0.0); create_title.add_css_class("heading"); root.append(&create_title);
        let add_slide = gtk::Button::with_label("Add Slide"); root.append(&add_slide);
        let section = gtk::Button::with_label("Assign section");
        let chooser = gtk::MenuButton::builder().label("Add Object").build();
        let choices = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let add = gtk::Button::with_label("Rich text");
        let add_equation = gtk::Button::with_label("Equation");
        let add_figure = gtk::Button::with_label("Figure…");
        let add_html=gtk::Button::with_label("Interactive HTML…");
        let add_video = gtk::Button::with_label("Video / animated GIF…");
        let popover = gtk::Popover::new(); popover.set_child(Some(&choices)); chooser.set_popover(Some(&popover));
        for button in [&add, &add_figure, &add_video, &add_html] {
            choices.append(button); let menu = popover.downgrade();
            button.connect_clicked(move |_| { if let Some(menu) = menu.upgrade() { menu.popdown(); } });
        }
        root.append(&chooser);root.append(&macros);root.append(&sections);root.append(&citations);
        let canvas_title=gtk::Label::new(Some("Canvas"));canvas_title.set_xalign(0.0);canvas_title.add_css_class("heading");root.append(&canvas_title);
        let snapping=gtk::CheckButton::with_label("Snap to objects and slide");snapping.set_tooltip_text(Some("Align the chosen reference point while dragging. Hold Alt to bypass; numeric edits and arrow nudges stay exact."));root.append(&snapping);
        let edit_title = gtk::Label::new(Some("Edit")); edit_title.set_xalign(0.0); edit_title.add_css_class("heading"); root.append(&edit_title);root.append(&section);
        let appearances=gtk::Button::with_label("Assign reveal order");root.append(&appearances);
        let objects=gtk::DropDown::from_strings(&[]);objects.set_tooltip_text(Some("Select any object on this slide, including objects outside the paper"));objects.update_property(&[gtk::accessible::Property::Label("Objects on this slide")]);root.append(&objects);
        let selection = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let label = gtk::Label::new(Some("Select an object on the slide"));
        label.set_wrap(true); label.set_xalign(0.0); label.add_css_class("heading");
        label.set_margin_start(10); label.set_margin_end(10); label.set_margin_top(10); label.set_margin_bottom(10);
        selection.append(&label); root.append(&selection);
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 8); root.append(&fields);
        let reference_label=gtk::Label::new(Some("Reference point"));reference_label.set_xalign(0.0);fields.append(&reference_label);
        let (diagram,reference_buttons)=reference_control();fields.append(&diagram);
        let position_error=gtk::Label::new(None);position_error.set_wrap(true);position_error.set_xalign(0.0);position_error.add_css_class("error");position_error.set_visible(false);fields.append(&position_error);
        let rect = std::array::from_fn(|index| {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let label = gtk::Label::new(Some(["X", "Y", "Width", "Height"][index])); label.set_hexpand(true); label.set_xalign(0.0);
            let input = if index < 2 { gtk::SpinButton::with_range(-1.0, 2.0, 0.01) }
                else { gtk::SpinButton::with_range(1.0, 2.0*if index==2 {dimensions.width as f64}else{dimensions.height as f64}, 1.0) };
            input.set_digits(if index < 2 { 5 } else { 3 }); input.set_width_chars(8);
            input.set_tooltip_text(Some(if index < 2 { "Selected reference point as a fraction of the slide: 0.5 is halfway. Off-slide positions are allowed within the bounded pasteboard." }
                else { "Size in slide units; independent of the position anchor" }));
            row.append(&label); row.append(&input); fields.append(&row); input
        });
        let text_fields = gtk::Box::new(gtk::Orientation::Vertical, 8); fields.append(&text_fields);
        let preset_label=gtk::Label::new(Some("Theme text style"));preset_label.set_xalign(0.0);text_fields.append(&preset_label);
        let text_preset=gtk::DropDown::from_strings(&["Custom","Title","Heading","Body","Caption"]);text_preset.set_tooltip_text(Some("Theme styles supply color, font and size. Manual changes override individual properties; Custom detaches the style."));text_fields.append(&text_preset);
        let reset_text_preset=gtk::Button::with_label("Reset style overrides");text_fields.append(&reset_text_preset);
        let text_label = gtk::Label::new(Some("Text")); text_label.set_xalign(0.0); text_fields.append(&text_label);
        let formatting = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        // Buttons send Markdown edits to the text buffer; they keep its selection.
        let bold = gtk::Button::with_label("B"); bold.add_css_class("heading"); bold.set_tooltip_text(Some("Bold · Ctrl+B"));
        let italic = gtk::Button::with_label("I"); italic.set_tooltip_text(Some("Italic · Ctrl+I"));
        let code = gtk::Button::with_label("Code"); code.set_tooltip_text(Some("Inline code"));
        for button in [&bold, &italic, &code] { button.set_focus_on_click(false); formatting.append(button); }
        let (math_menu,math_buttons)=math_choices();formatting.append(&math_menu);
        text_fields.append(&formatting);
        let text = gtk::TextView::new(); text.set_wrap_mode(gtk::WrapMode::WordChar);
        text.set_left_margin(8); text.set_right_margin(8); text.set_top_margin(8); text.set_bottom_margin(8);
        let scroll = gtk::ScrolledWindow::builder().has_frame(true).min_content_height(110).child(&text).build(); text_fields.append(&scroll);
        let fonts=gtk::Box::new(gtk::Orientation::Vertical,6);text_fields.append(&fonts);
        let fonts_title=gtk::Label::new(Some("Fonts"));fonts_title.set_xalign(0.0);fonts_title.add_css_class("heading");fonts.append(&fonts_title);
        let inherit_font=gtk::CheckButton::with_label("Use default fonts");inherit_font.set_active(true);fonts.append(&inherit_font);
        let text_label=gtk::Label::new(Some("Text font"));text_label.set_xalign(0.0);fonts.append(&text_label);
        let family=gtk::FontDialogButton::new(Some(gtk::FontDialog::new()));family.set_level(gtk::FontLevel::Family);family.set_sensitive(false);fonts.append(&family);
        let code_label=gtk::Label::new(Some("Monospace font"));code_label.set_xalign(0.0);fonts.append(&code_label);
        let code_font=mono_picker();code_font.set_sensitive(false);code_font.set_tooltip_text(Some("Monospace font for this object's inline and multiline code"));fonts.append(&code_font);
        let rich_panel=gtk::CheckButton::with_label("Background");text_fields.append(&rich_panel);
        let math_fields = gtk::Box::new(gtk::Orientation::Vertical, 8); fields.append(&math_fields);
        let source_label = gtk::Label::new(Some("LaTeX")); source_label.set_xalign(0.0); math_fields.append(&source_label);
        let latex = gtk::TextView::new(); latex.set_monospace(true); latex.set_wrap_mode(gtk::WrapMode::WordChar);
        latex.set_tooltip_text(Some("Enter LaTeX without $ delimiters. Changes commit when you leave this field."));
        let source_scroll = gtk::ScrolledWindow::builder().has_frame(true).min_content_height(110).child(&latex).build(); math_fields.append(&source_scroll);
        let caption = gtk::Entry::builder().placeholder_text("Optional caption").build(); math_fields.append(&caption);
        let panel = gtk::CheckButton::with_label("Background"); math_fields.append(&panel);
        let figure_fields = gtk::Box::new(gtk::Orientation::Vertical, 8); fields.append(&figure_fields);
        let figure_source = gtk::Label::new(None); figure_source.set_wrap(true); figure_source.set_xalign(0.0); figure_source.set_selectable(true);
        figure_source.set_wrap_mode(gtk::pango::WrapMode::WordChar);figure_source.set_max_width_chars(45);
        let source_details=gtk::MenuButton::builder().label("Source details").build();let popover=gtk::Popover::new();let details=gtk::Box::new(gtk::Orientation::Vertical,8);details.set_margin_start(12);details.set_margin_end(12);details.set_margin_top(12);details.set_margin_bottom(12);details.append(&figure_source);popover.set_child(Some(&details));source_details.set_popover(Some(&popover));figure_fields.append(&source_details);
        let figure_status = gtk::Label::new(None); figure_status.set_wrap(true); figure_status.set_xalign(0.0); figure_fields.append(&figure_status);
        let relink = gtk::Button::with_label("Relink…"); figure_fields.append(&relink);
        let make_copy=gtk::Button::with_label("Make project copy");make_copy.set_tooltip_text(Some("Copy these sources into this project. Shared sources update together; originals are kept. Save the project first if needed."));figure_fields.append(&make_copy);
        let fit_figure = gtk::Button::with_label("Fit box to image"); fit_figure.set_visible(false); figure_fields.append(&fit_figure);
        fit_figure.set_tooltip_text(Some("Remove empty space around the image without moving its visible content"));
        let interact_html=gtk::Button::with_label("Interact with HTML");interact_html.set_visible(false);figure_fields.append(&interact_html);
        let video_fields=gtk::Box::new(gtk::Orientation::Vertical,8); fields.append(&video_fields);
        let preview_video=gtk::Button::with_label("Preview video");video_fields.append(&preview_video);
        let video_placement=gtk::DropDown::from_strings(&["Full screen","On slide"]);video_placement.set_tooltip_text(Some("Playback size in Lectern presentation mode and exported HTML"));
        let placement_label=gtk::Label::new(Some("Playback size"));placement_label.set_xalign(0.0);video_fields.append(&placement_label);video_fields.append(&video_placement);
        let video_loop=gtk::CheckButton::with_label("Loop video");video_loop.set_tooltip_text(Some("Repeat playback while the preview is open"));video_fields.append(&video_loop);
        let video_muted=gtk::CheckButton::with_label("Muted");video_muted.set_tooltip_text(Some("Keep video audio muted"));video_fields.append(&video_muted);
        let video_hint=gtk::Label::new(None);video_hint.set_wrap(true);video_hint.set_xalign(0.0);video_fields.append(&video_hint);
        let appearance = gtk::Box::new(gtk::Orientation::Vertical, 8); fields.append(&appearance);
        let alignment_label = gtk::Label::new(Some("Alignment")); alignment_label.set_xalign(0.0); appearance.append(&alignment_label);
        let alignment = gtk::DropDown::from_strings(&["Left", "Center", "Right"]); appearance.append(&alignment);
        let font_label = gtk::Label::new(Some("Font size")); font_label.set_xalign(0.0); appearance.append(&font_label);
        let font = gtk::SpinButton::with_range(4.0, 512.0, 1.0); font.set_digits(1); appearance.append(&font);
        let paint = crate::color_control::ColorControl::new("Color");
        let color = paint.entry.clone(); let color_picker = paint.picker.clone();
        appearance.append(&paint.root);
        let error=gtk::Label::new(None);error.set_wrap(true);error.set_xalign(0.0);error.add_css_class("error");error.set_visible(false);let position=position_error.downgrade();error.connect_label_notify(move|label|{let message=label.label();let bounds=message.as_str()=="Object exceeds the pasteboard limits";label.set_visible(!message.is_empty()&&!bounds);if let Some(position)=position.upgrade(){position.set_label(if bounds{message.as_str()}else{""});position.set_visible(bounds);}});fields.append(&error);
        let arrange = gtk::Label::new(Some("Arrange")); arrange.set_xalign(0.0); arrange.add_css_class("heading"); fields.append(&arrange);
        let layers = ["Backward", "Forward", "To Back", "To Front"].map(gtk::Button::with_label);
        for (button, hint) in layers.iter().zip(["Move back one object", "Move forward one object", "Send behind all objects", "Bring ahead of all objects"]) {
            button.set_tooltip_text(Some(hint)); button.set_hexpand(true); button.set_focus_on_click(false);
        }
        for pair in layers.chunks(2) {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            for button in pair { row.append(button); } fields.append(&row);
        }
        let delete = gtk::Button::with_label("Delete object"); delete.add_css_class("destructive-action"); fields.append(&delete);
        for (button, marker) in [(bold, "**"), (italic, "*"), (code, "`"), (math_buttons[0].clone(),"$"), (math_buttons[1].clone(),"$$")] {
            let view = text.downgrade();
            button.connect_clicked(move |_| { if let Some(view) = view.upgrade() { format_buffer(&view.buffer(), marker); view.grab_focus(); } });
        }
        for spin in rect.iter().chain(std::iter::once(&font)) { focus_only_scroll(spin); }
        let inline_tools=gtk::Box::new(gtk::Orientation::Vertical,6);inline_tools.set_margin_start(12);inline_tools.set_margin_end(12);inline_tools.set_margin_top(8);inline_tools.set_margin_bottom(8);inline_tools.set_visible(false);
        let tools=gtk::Box::new(gtk::Orientation::Horizontal,4);inline_tools.append(&tools);
        let mut inline_format=Vec::new();
        for(label,marker)in[("B","**"),("I","*"),("Code","`")] {let b=gtk::Button::with_label(label);b.set_tooltip_text(Some(match marker{"**"=>"Bold · Ctrl+B","*"=>"Italic · Ctrl+I",_=>"Inline code; a multiline selection creates a code block"}));b.set_focus_on_click(false);tools.append(&b);inline_format.push((b,marker.into()));}
        let (menu,math)=math_choices();tools.append(&menu);for(b,marker)in math.into_iter().zip(["$","$$"]){inline_format.push((b,marker.into()));}
        let actions=gtk::Box::new(gtk::Orientation::Horizontal,4);inline_tools.append(&actions);
        let inline_alignment=gtk::DropDown::from_strings(&["Left","Center","Right"]);inline_alignment.set_tooltip_text(Some("Text alignment"));inline_alignment.set_hexpand(true);actions.append(&inline_alignment);
        let finish_inline=gtk::Button::from_icon_name("object-select-symbolic");finish_inline.set_tooltip_text(Some("Finish editing · Ctrl+Enter"));finish_inline.update_property(&[gtk::accessible::Property::Label("Finish editing")]);finish_inline.set_focus_on_click(false);actions.append(&finish_inline);
        let cancel_inline=gtk::Button::from_icon_name("process-stop-symbolic");cancel_inline.set_tooltip_text(Some("Cancel editing · Escape"));cancel_inline.update_property(&[gtk::accessible::Property::Label("Cancel editing")]);cancel_inline.set_focus_on_click(false);actions.append(&cancel_inline);
        fields.set_visible(false);
        Self { citations,default_code_font,appearances,snapping,objects,object_ids:Rc::new(RefCell::new(Vec::new())),object_labels:Rc::new(RefCell::new(Vec::new())),inline_tools,inline_format,inline_alignment,finish_inline,cancel_inline,rich_panel,code_font, paint, preview_video, position_error,reference:Rc::new(Cell::new(Default::default())),reference_buttons,current_rect:Rc::new(Cell::new(None)),source_details,make_copy,add_html,interact_html,text_preset,reset_text_preset,reset_style:Rc::new(Cell::new(false)),add_video, video_fields, video_placement, video_loop, video_muted, video_hint, alignment, dimensions, rect_values: Rc::new(Cell::new([0.0;4])), rect_display: Rc::new(RefCell::new(Default::default())), palette, template, sections, section, root, pending: Rc::new(Cell::new(false)), revision: Rc::new(Cell::new(0)), syncing: Rc::new(Cell::new(false)), error, label, fields, rect, text, text_fields, math_fields, latex, caption, panel, appearance, font, presentation_font, family, inherit_font, color, color_picker, delete, add, add_equation, add_figure, figure_fields, figure_source, figure_status, relink, fit_figure, macros, add_slide, layers }
    }
    pub fn connect_commits(&self, commit: impl Fn() + 'static) {
        let commit: Rc<dyn Fn()> = Rc::new(commit);
        let notify: Rc<dyn Fn()> = {
            let syncing = self.syncing.clone(); let pending = self.pending.clone();
            Rc::new(move || { if !syncing.get() { pending.set(true); } })
        };
        for spin in self.rect.iter().chain(std::iter::once(&self.font)) {
            let changed = notify.clone(); spin.connect_changed(move |_| changed());
            let changed = notify.clone(); let syncing = self.syncing.clone(); let apply_step = commit.clone();
            spin.connect_value_changed(move |_| {
                if syncing.get() { return; }
                changed(); apply_step();
            });
        }
        let changed=notify.clone();let apply=commit.clone();let syncing=self.syncing.clone();self.text_preset.connect_selected_notify(move |_|{if !syncing.get(){changed();apply();}});
        let changed=notify.clone();let apply=commit.clone();let flag=self.reset_style.clone();self.reset_text_preset.connect_clicked(move |_|{flag.set(true);changed();apply();});
        let changed=notify.clone();let apply=commit.clone();let syncing=self.syncing.clone();self.rich_panel.connect_toggled(move |_|{if !syncing.get(){changed();apply();}});

        let changed = notify.clone(); let apply = commit.clone(); let syncing = self.syncing.clone();
        self.alignment.connect_selected_notify(move |_| { if !syncing.get() { changed(); apply(); } });
        let changed = notify.clone(); self.text.buffer().connect_changed(move |_| changed());
        let changed = notify.clone(); self.latex.buffer().connect_changed(move |_| changed());
        let changed = notify.clone(); self.caption.connect_changed(move |_| changed());
        let changed = notify.clone(); let apply = commit.clone(); self.panel.connect_toggled(move |_| { changed(); apply(); });
        let changed=notify.clone();let apply=commit.clone();let syncing=self.syncing.clone();self.video_placement.connect_selected_notify(move |_|{if !syncing.get(){changed();apply();}});
        for button in [&self.video_loop,&self.video_muted] {
            let changed=notify.clone();let apply=commit.clone();let syncing=self.syncing.clone();
            button.connect_toggled(move |_|{if !syncing.get(){changed();apply();}});
        }
        self.paint.connect(self.syncing.clone(), notify.clone(), commit.clone());
        for widget in self.rect.iter().chain(std::iter::once(&self.font)).map(|spin| spin.clone().upcast::<gtk::Widget>())
            .chain([self.text.clone().upcast(), self.latex.clone().upcast(), self.caption.clone().upcast()]) {
            let focus = gtk::EventControllerFocus::new();
            let commit = commit.clone();
            focus.connect_leave(move |_| commit());
            widget.add_controller(focus);
        }
        for widget in self.rect.iter().chain(std::iter::once(&self.font)).map(|spin| spin.clone().upcast::<gtk::Widget>())
            .chain([self.caption.clone().upcast()]) {
            let keys = gtk::EventControllerKey::new(); keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            let commit = commit.clone();
            keys.connect_key_pressed(move |_, key, _, _| {
                if [gtk::gdk::Key::Return, gtk::gdk::Key::KP_Enter].contains(&key) { commit(); return adw::glib::Propagation::Stop; }
                adw::glib::Propagation::Proceed
            });
            widget.add_controller(keys);
        }
        for picker in [&self.family,&self.code_font]{
            let pending=self.pending.clone();let syncing=self.syncing.clone();let commit_font=commit.clone();let inherit=self.inherit_font.downgrade();
            picker.connect_font_desc_notify(move |_|{
                if syncing.get(){return;}pending.set(true);
                if let Some(inherit)=inherit.upgrade(){if inherit.is_active(){inherit.set_active(false);return;}}
                commit_font();
            });
        }
        let pending=self.pending.clone();let syncing=self.syncing.clone();let commit_font=commit.clone();let family=self.family.downgrade();let code=self.code_font.downgrade();
        self.inherit_font.connect_toggled(move |inherit|{
            if let Some(f)=family.upgrade(){f.set_sensitive(!inherit.is_active());}if let Some(f)=code.upgrade(){f.set_sensitive(!inherit.is_active());}
            if syncing.get(){return;}pending.set(true);commit_font();
        });
        let keys = gtk::EventControllerKey::new(); keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let buffer = self.text.buffer();
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            if !modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK) { return adw::glib::Propagation::Proceed; }
            let marker = if key == gtk::gdk::Key::b { "**" } else if key == gtk::gdk::Key::i { "*" } else { return adw::glib::Propagation::Proceed; };
            format_buffer(&buffer, marker);
            adw::glib::Propagation::Stop
        });
        self.text.add_controller(keys);
    }
    pub fn sync_objects(&self,elements:&[Element],selected:Option<&str>,size:Dimensions){
        let old=self.syncing.replace(true);
        let mut labels:Vec<String>=elements.iter().enumerate().map(|(i,e)|{
            let name=match &e.content{Content::Text{text,..}=>text.lines().next().unwrap_or("Rich text").chars().take(28).collect::<String>(),Content::Math{..}=>"Equation".into(),Content::Figure{..}=>"Figure".into(),Content::Video{..}=>"Video".into(),Content::InteractiveHtml{..}=>"Interactive HTML".into(),Content::Diagram{..}=>"Diagram".into()};
            format!("{} · {}{}",i+1,name,if lectern::canvas::on_slide(e.rect,size){""}else{" · off-slide"})
        }).collect();
        labels.insert(0,"Select an object".into());
        let ids:Vec<String>=std::iter::once(String::new()).chain(elements.iter().map(|e|e.id.clone())).collect();
        if *self.object_labels.borrow()!=labels||*self.object_ids.borrow()!=ids{
            let names:Vec<&str>=labels.iter().map(String::as_str).collect();self.objects.set_model(Some(&gtk::StringList::new(&names)));
            *self.object_labels.borrow_mut()=labels;*self.object_ids.borrow_mut()=ids;
        }
        self.objects.set_selected(elements.iter().position(|e|Some(e.id.as_str())==selected).map(|n|n as u32+1).unwrap_or(0));
        self.objects.set_sensitive(!elements.is_empty());
        self.syncing.set(old);
    }
    pub fn resolve_color(&self, deck: &lectern::model::Deck) {
        if self.pending.get() { return; }
        let old=self.syncing.replace(true);
        // show_design supplies inheritance status; refresh theme-resolved swatches here.
        let inherited=self.paint.inherited.get();
        self.paint.sync(deck,inherited,self.paint.inherit.is_visible());
        self.syncing.set(old);
    }
    pub fn set_presentation_font(&self, family: &str) {
        let old = self.syncing.replace(true);
        self.presentation_font.set_font_desc(&gtk::pango::FontDescription::from_string(family));
        self.syncing.set(old);
    }
    pub fn connect_presentation_font(&self, callback: impl Fn(String) + 'static) {
        let syncing = self.syncing.clone();
        self.presentation_font.connect_font_desc_notify(move |button| {
            if syncing.get() { return; }
            if let Some(family) = button.font_desc().and_then(|desc| desc.family()) { callback(family.to_string()); }
        });
    }
    pub fn show_design(&self,element:Option<&Element>,deck:&lectern::model::Deck){
        self.set_presentation_font(&deck.default_font);let old=self.syncing.replace(true);self.default_code_font.set_font_desc(&gtk::pango::FontDescription::from_string(&deck.default_code_font));self.syncing.set(old);
        let resolved=element.cloned().map(|mut e|{if let Content::Text{style,..}=&mut e.content{*style=lectern::customization::resolved_text_style(deck,style);}e});self.show(resolved.as_ref());
        let fonts_inherited=matches!(element.map(|e|&e.content),Some(Content::Text{style,..}) if (style.font_family.is_none()||(style.preset.is_some()&&!style.preset_overrides.font_family))&&style.code_font_family.is_none());
        let old=self.syncing.replace(true);self.inherit_font.set_active(fonts_inherited);self.family.set_sensitive(!fonts_inherited);self.code_font.set_sensitive(!fonts_inherited);self.syncing.set(old);
        let (inherited,has_preset)=match element.map(|e|&e.content){Some(Content::Text{style,..})=>(style.preset.is_some()&&!style.preset_overrides.color,style.preset.is_some()),_=>(false,false)};
        let old=self.syncing.replace(true);self.paint.sync(deck,inherited,has_preset);self.syncing.set(old);
    }
    pub fn show(&self, element: Option<&Element>) {
        self.syncing.set(true);
        self.reset_style.set(false);
        self.paint.intent.set(None);
        self.pending.set(false);
        self.revision.set(self.revision.get().wrapping_add(1));
        self.error.set_label("");
        self.populate(element);
        self.syncing.set(false);
    }
    fn populate(&self, element: Option<&Element>) {
        self.fields.set_visible(element.is_some());
        let Some(element) = element else { self.current_rect.set(None);self.label.set_label("Select an object on the slide"); return; };
        self.label.set_label(&format!("Selected: {}", match element.content { Content::Text { .. } => "Rich text", Content::Math { .. } => "Equation", Content::Diagram { .. } => "Diagram", Content::Figure { .. } => "Figure", Content::InteractiveHtml{..}=>"Interactive HTML", Content::Video {..} => "Video" }));
        self.sync_rect(element.rect);
        self.text_fields.set_visible(matches!(element.content, Content::Text { .. }));
        self.math_fields.set_visible(matches!(element.content, Content::Math { .. }));
        self.figure_fields.set_visible(matches!(element.content, Content::Figure { .. } | Content::Video {..} | Content::InteractiveHtml{..}));
        self.interact_html.set_visible(matches!(element.content,Content::InteractiveHtml{..}));self.relink.set_label(if matches!(element.content,Content::InteractiveHtml{..}){"Relink HTML + preview…"}else{"Relink…"});
        self.video_fields.set_visible(matches!(element.content,Content::Video {..}));
        if let Content::Video {playback,..}=&element.content {
            self.video_placement.set_selected(if playback.placement==lectern::model::VideoPlacement::Fullscreen{0}else{1});self.video_loop.set_active(playback.looping); self.video_muted.set_active(playback.muted);
        }
        self.appearance.set_visible(matches!(element.content, Content::Text { .. } | Content::Math { .. }));
        if let Content::Math { latex, caption, style } = &element.content {
            self.latex.buffer().set_text(latex); self.caption.set_text(caption); self.panel.set_active(style.panel);
            self.font.set_value(style.font_size); self.color.set_text(&style.color);
            self.alignment.set_selected(match style.align { lectern::model::Alignment::Left => 0, lectern::model::Alignment::Center => 1, lectern::model::Alignment::Right => 2 });
            if let Ok(rgba) = gtk::gdk::RGBA::parse(&style.color) { self.color_picker.set_rgba(&rgba); }
        }
        if let Content::Text { text, style } = &element.content {
            self.rich_panel.set_active(style.panel);self.code_font.set_font_desc(&gtk::pango::FontDescription::from_string(style.code_font_family.as_deref().unwrap_or(&self.default_code_font.font_desc().and_then(|d|d.family()).map(|f|f.to_string()).unwrap_or_else(lectern::model::default_code_font))));
            self.inline_alignment.set_selected(match style.align{lectern::model::Alignment::Left=>0,lectern::model::Alignment::Center=>1,lectern::model::Alignment::Right=>2});
            self.text_preset.set_selected(match style.preset{None=>0,Some(lectern::model::TextKind::Title)=>1,Some(lectern::model::TextKind::Heading)=>2,Some(lectern::model::TextKind::Body)=>3,Some(lectern::model::TextKind::Caption)=>4});self.reset_text_preset.set_sensitive(style.preset.is_some());
            self.text.buffer().set_text(text); self.font.set_value(style.font_size); self.color.set_text(&style.color);
            self.alignment.set_selected(match style.align { lectern::model::Alignment::Left => 0, lectern::model::Alignment::Center => 1, lectern::model::Alignment::Right => 2 });
            let inherited=style.font_family.is_none()&&style.code_font_family.is_none();self.inherit_font.set_active(inherited);self.family.set_sensitive(!inherited);self.code_font.set_sensitive(!inherited);
            let default_family = self.presentation_font.font_desc().and_then(|desc| desc.family()).map(|name| name.to_string()).unwrap_or_else(lectern::model::default_font);
            self.family.set_font_desc(&gtk::pango::FontDescription::from_string(style.font_family.as_deref().unwrap_or(&default_family)));
            if let Ok(rgba) = gtk::gdk::RGBA::parse(&style.color) { self.color_picker.set_rgba(&rgba); }
        }
    }
    pub fn set_reference(&self,point:lectern::editor::ReferencePoint){
        self.reference.set(point);for(i,b)in self.reference_buttons.iter().enumerate(){b.set_active(i==point.index());}if let Some(rect)=self.current_rect.get(){self.sync_rect(rect);}
    }
    pub fn sync_rect(&self, rect: Rect) {
        self.current_rect.set(Some(rect));
        let old = self.syncing.replace(true);
        let [x, y] = lectern::editor::fractional_position(rect, self.dimensions,self.reference.get());
        for (input, value) in self.rect.iter().zip([x, y, rect.width, rect.height]) { input.set_value(value); }
        *self.rect_display.borrow_mut() = std::array::from_fn(|i| self.rect[i].text().to_string());
        self.rect_values.set(std::array::from_fn(|i| self.rect[i].value()));
        self.syncing.set(old);
    }
    pub fn update(&self, element: &mut Element, deck:&lectern::model::Deck) -> bool {
        let mut resync=self.paint.intent.get().is_some();
        let changed: [bool; 4] = std::array::from_fn(|i| self.rect[i].text().as_str() != self.rect_display.borrow()[i] || self.rect[i].value() != self.rect_values.get()[i]);
        let syncing = self.syncing.replace(true);
        // Do not parse rounded display text for untouched coordinates, especially
        // after a rejected draft: doing so turns an unchanged edge into drift.
        for(i,spin)in self.rect.iter().enumerate(){if changed[i]{spin.update();}}
        self.font.update();
        self.syncing.set(syncing);
        element.rect = lectern::editor::apply_reference_fields(element.rect, self.dimensions,self.reference.get(),
            std::array::from_fn(|i| changed[i].then(|| self.rect[i].value())));
        if let Content::Text { text, style } = &mut element.content {
            style.panel=self.rich_panel.is_active();style.code_font_family=if self.inherit_font.is_active(){None}else{self.code_font.font_desc().and_then(|d|d.family()).map(|f|f.to_string())};
            let buffer = self.text.buffer(); *text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).to_string();
            let kind=match self.text_preset.selected(){1=>Some(lectern::model::TextKind::Title),2=>Some(lectern::model::TextKind::Heading),3=>Some(lectern::model::TextKind::Body),4=>Some(lectern::model::TextKind::Caption),_=>None};
            if kind!=style.preset || self.reset_style.replace(false){*style=lectern::customization::apply_text_preset(deck,style,kind);resync=true;}
            else {
                let previous=lectern::customization::resolved_text_style(deck,style);let family=if self.inherit_font.is_active(){None}else{self.family.font_desc().and_then(|d|d.family()).map(|f|f.to_string())};
                if style.preset.is_some(){style.preset_overrides.font_size|=previous.font_size!=self.font.value();style.preset_overrides.color=self.paint.intent.get().unwrap_or(style.preset_overrides.color || previous.color!=self.color.text());style.preset_overrides.font_family=!self.inherit_font.is_active();}
                style.font_size=self.font.value();style.color=self.color.text().into();style.font_family=family;
                if self.paint.intent.get()==Some(false){let resolved=lectern::customization::resolved_text_style(deck,style);style.color=resolved.color;resync=true;}
            }
            style.align = match self.alignment.selected() { 1 => lectern::model::Alignment::Center, 2 => lectern::model::Alignment::Right, _ => lectern::model::Alignment::Left };
        }
        if let Content::Video {playback,..}=&mut element.content {playback.placement=if self.video_placement.selected()==1{lectern::model::VideoPlacement::Slide}else{lectern::model::VideoPlacement::Fullscreen};playback.looping=self.video_loop.is_active();playback.muted=self.video_muted.is_active();}
        if let Content::Math { latex, caption, style } = &mut element.content {
            let buffer = self.latex.buffer(); *latex = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).to_string();
            *caption = self.caption.text().to_string(); style.panel = self.panel.is_active();
            style.font_size = self.font.value(); style.color = self.color.text().to_string();
            style.align = match self.alignment.selected() { 1 => lectern::model::Alignment::Center, 2 => lectern::model::Alignment::Right, _ => lectern::model::Alignment::Left };
        }
        resync
    }
}

fn format_buffer(buffer: &gtk::TextBuffer, marker: &str) {
    let source = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true);
    let (start, end) = buffer.selection_bounds().map(|(a,b)| (a.offset(), b.offset()))
        .unwrap_or((buffer.cursor_position(), buffer.cursor_position()));
    let selected:String=source.chars().skip(start as usize).take((end-start).max(0) as usize).collect();
    let marker=if marker=="`"&&selected.contains('\n'){"```"}else{marker};
    let (text, a, b) = lectern::editor::toggle_format(&source, start as usize, end as usize, marker);
    buffer.begin_user_action();
    let mut first = buffer.start_iter(); let mut last = buffer.end_iter();
    buffer.delete(&mut first, &mut last); buffer.insert(&mut first, &text);
    buffer.select_range(&buffer.iter_at_offset(a as i32), &buffer.iter_at_offset(b as i32)); buffer.end_user_action();
}

/// Let an unfocused spin pass wheel events to the panel's scrolled window.
/// GTK's own numeric wheel handler remains unchanged while the field has focus.
pub(crate) fn focus_only_scroll(spin: &gtk::SpinButton) {
    let controllers = spin.observe_controllers();
    let scrolls: Vec<_> = (0..controllers.n_items()).filter_map(|index|
        controllers.item(index)?.downcast::<gtk::EventControllerScroll>().ok())
        .map(|controller| {let phase=controller.propagation_phase();controller.set_propagation_phase(gtk::PropagationPhase::None);(controller,phase)}).collect();
    let focus = gtk::EventControllerFocus::new();
    focus.connect_contains_focus_notify(move |focus| {
        for (controller,phase) in &scrolls {
            controller.set_propagation_phase(if focus.contains_focus() {*phase} else {gtk::PropagationPhase::None});
        }
    });
    spin.add_controller(focus);
}

fn math_choices()->(gtk::MenuButton,[gtk::Button;2]) {
    let menu=gtk::MenuButton::builder().label("Math").build();menu.set_tooltip_text(Some("Insert inline math or a display equation"));
    let popover=gtk::Popover::new();let choices=gtk::Box::new(gtk::Orientation::Vertical,4);
    let buttons=[gtk::Button::with_label("Inline math"),gtk::Button::with_label("Display equation")];
    for b in &buttons {b.set_focus_on_click(false);choices.append(b);let weak=popover.downgrade();b.connect_clicked(move |_|{if let Some(p)=weak.upgrade(){p.popdown();}});}
    popover.set_child(Some(&choices));menu.set_popover(Some(&popover));(menu,buttons)
}

fn mono_picker()->gtk::FontDialogButton{
 let dialog=gtk::FontDialog::new();let filter=gtk::CustomFilter::new(|object|object.downcast_ref::<gtk::pango::FontFamily>().is_none_or(|f|gtk::pango::prelude::FontFamilyExt::is_monospace(f)));dialog.set_filter(Some(&filter));
 let button=gtk::FontDialogButton::new(Some(dialog));button.set_level(gtk::FontLevel::Family);button
}

/// Shared graphical nine-point reference selector. Preference only; callbacks own behavior.
pub(crate) fn reference_control()->(gtk::Overlay,[gtk::ToggleButton;9]){
let diagram=gtk::Overlay::new();diagram.set_size_request(132,84);diagram.set_hexpand(true);diagram.set_halign(gtk::Align::Fill);diagram.set_tooltip_text(Some("Choose which point X and Y describe. Changing the reference does not move the object."));
        let outline=gtk::Box::new(gtk::Orientation::Vertical,0);outline.add_css_class("reference-outline");outline.set_margin_top(14);outline.set_margin_bottom(14);outline.set_can_target(false);outline.set_vexpand(true);let frame=gtk::Grid::new();frame.set_column_homogeneous(true);
        frame.attach(&gtk::Box::new(gtk::Orientation::Horizontal,0),0,0,1,1);
        frame.attach(&outline,1,0,4,1);
        frame.attach(&gtk::Box::new(gtk::Orientation::Horizontal,0),5,0,1,1);
        diagram.set_child(Some(&frame));
        let grid=gtk::Grid::new();grid.set_row_homogeneous(true);grid.set_column_homogeneous(true);let reference_buttons=std::array::from_fn(|i|{let point=lectern::editor::ReferencePoint::ALL[i];let button=gtk::ToggleButton::new();button.set_size_request(20,20);button.add_css_class("reference-point");button.set_halign(gtk::Align::Center);button.set_valign(gtk::Align::Center);button.set_focus_on_click(false);button.set_tooltip_text(Some(point.label()));button.update_property(&[gtk::accessible::Property::Label(point.label())]);button.set_active(i==4);grid.attach(&button,(i%3) as i32,(i/3) as i32,1,1);button});diagram.add_overlay(&grid);
(diagram,reference_buttons)
}

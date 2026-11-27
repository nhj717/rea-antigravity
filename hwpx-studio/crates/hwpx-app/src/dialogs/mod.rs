mod app_settings;
mod char_shape;
mod editing;
mod file_backstage;
mod insert;
mod page;
mod para_shape;
mod review;

#[cfg(test)]
mod dialogs_tests;

use eframe::egui;

use crate::state::YachaeApp;

pub fn draw_all_dialogs(app: &mut YachaeApp, ctx: &egui::Context) {
    file_backstage::draw_file_backstage(app, ctx);
    char_shape::draw_char_shape_dialog(app, ctx);
    para_shape::draw_para_shape_dialog(app, ctx);
    page::draw_page_setup_dialog(app, ctx);
    editing::draw_find_replace_dialog(app, ctx);
    editing::draw_char_map_dialog(app, ctx);
    review::draw_word_count_dialog(app, ctx);
    review::draw_doc_info_dialog(app, ctx);
    insert::draw_header_footer_dialog(app, ctx);
    insert::draw_table_dialog(app, ctx);
    insert::draw_shape_dialog(app, ctx);
    review::draw_pii_dialog(app, ctx);
    review::draw_proof_dialog(app, ctx);
    review::draw_compare_dialog(app, ctx);
    insert::draw_memo_dialog(app, ctx);
    insert::draw_footnote_dialog(app, ctx);
    insert::draw_hyperlink_dialog(app, ctx);
    editing::draw_hanja_dialog(app, ctx);
    editing::draw_snippet_dialog(app, ctx);
    insert::draw_equation_dialog(app, ctx);
    app_settings::draw_settings_dialog(app, ctx);
    app_settings::draw_format_painter_dialog(app, ctx);
    app_settings::draw_cell_split_dialog(app, ctx);
    page::draw_columns_dialog(app, ctx);
    page::draw_page_number_dialog(app, ctx);
    app_settings::draw_styles_dialog(app, ctx);
    app_settings::draw_password_dialog(app, ctx);
    app_settings::draw_print_dialog(app, ctx);
}

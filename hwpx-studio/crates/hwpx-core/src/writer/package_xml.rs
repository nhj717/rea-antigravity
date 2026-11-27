use crate::model::Document;

use super::xml_escape;

pub(super) fn build_version_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<hv:HCFVersion xmlns:hv="http://www.hancom.co.kr/hwpml/2011/version" tagetApplication="WORDPROCESSOR" major="5" minor="1" micro="0" buildNumber="0" os="1" xmlVersion="1.4" application="YachaeHangul-HWP2018" appVersion="1, 0, 0, 0"/>
"#
    .to_string()
}

pub(super) fn build_container_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<ocf:container xmlns:ocf="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:hpf="http://www.hancom.co.kr/schema/2011/hpf">
  <ocf:rootfiles>
    <ocf:rootfile full-path="Contents/content.hpf" media-type="application/hwpml-package+xml"/>
    <ocf:rootfile full-path="Preview/PrvText.txt" media-type="text/plain"/>
    <ocf:rootfile full-path="META-INF/container.rdf" media-type="application/rdf+xml"/>
  </ocf:rootfiles>
</ocf:container>
"#
    .to_string()
}

pub(super) fn build_manifest_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<odf:manifest xmlns:odf="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"/>
"#
    .to_string()
}

pub(super) fn build_container_rdf() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="">
    <ns0:hasPart xmlns:ns0="http://www.hancom.co.kr/hwpml/2016/meta/pkg#" rdf:resource="Contents/header.xml"/>
  </rdf:Description>
  <rdf:Description rdf:about="Contents/header.xml">
    <rdf:type rdf:resource="http://www.hancom.co.kr/hwpml/2016/meta/pkg#HeaderFile"/>
  </rdf:Description>
  <rdf:Description rdf:about="">
    <ns0:hasPart xmlns:ns0="http://www.hancom.co.kr/hwpml/2016/meta/pkg#" rdf:resource="Contents/section0.xml"/>
  </rdf:Description>
  <rdf:Description rdf:about="Contents/section0.xml">
    <rdf:type rdf:resource="http://www.hancom.co.kr/hwpml/2016/meta/pkg#SectionFile"/>
  </rdf:Description>
  <rdf:Description rdf:about="">
    <rdf:type rdf:resource="http://www.hancom.co.kr/hwpml/2016/meta/pkg#Document"/>
  </rdf:Description>
</rdf:RDF>
"#
    .to_string()
}

pub(super) fn build_settings_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<ha:HWPApplicationSetting xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0">
  <ha:CaretPosition listIDRef="0" paraIDRef="0" pos="0"/>
</ha:HWPApplicationSetting>
"#
    .to_string()
}

pub(super) fn build_content_hpf(doc: &Document, images: &[(String, String, String)]) -> String {
    let mut bin_items = String::new();
    for (id, href, mime) in images {
        bin_items.push_str(&format!(
            "    <opf:item id=\"{}\" href=\"{}\" media-type=\"{}\" isEmbeded=\"1\"/>\n",
            xml_escape(id),
            xml_escape(href),
            xml_escape(mime)
        ));
    }

    let _page_num_pos = doc.page.page_number_pos.as_hwpx();
    let pw_meta = doc
        .metadata
        .password_hash
        .as_deref()
        .map(|h| {
            format!(
                "\n    <opf:meta name=\"PasswordHash\" content=\"text\">{}</opf:meta>",
                xml_escape(h)
            )
        })
        .unwrap_or_default();
    let desc_meta = if doc.metadata.description.is_empty() {
        String::new()
    } else {
        format!(
            "\n    <opf:meta name=\"description\" content=\"text\">{}</opf:meta>",
            xml_escape(&doc.metadata.description)
        )
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<opf:package xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hp10="http://www.hancom.co.kr/hwpml/2016/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core" xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" xmlns:hhs="http://www.hancom.co.kr/hwpml/2011/history" xmlns:hm="http://www.hancom.co.kr/hwpml/2011/master-page" xmlns:hpf="http://www.hancom.co.kr/schema/2011/hpf" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf/" version="" unique-identifier="" id="">
  <opf:metadata>
    <opf:title>{title}</opf:title>
    <opf:language>{lang}</opf:language>
    <opf:meta name="creator" content="text">{creator}</opf:meta>
    <opf:meta name="subject" content="text">{subject}</opf:meta>
    <opf:meta name="keyword" content="text">{keywords}</opf:meta>
    <opf:meta name="CreatedDate" content="text">{created}</opf:meta>
    <opf:meta name="ModifiedDate" content="text">{modified}</opf:meta>
    <opf:meta name="ReadOnly" content="text">{readonly}</opf:meta>{desc_meta}{pw_meta}
  </opf:metadata>
  <opf:manifest>
    <opf:item id="header" href="Contents/header.xml" media-type="application/xml"/>
    <opf:item id="section0" href="Contents/section0.xml" media-type="application/xml"/>
    <opf:item id="settings" href="settings.xml" media-type="application/xml"/>
{bin_items}  </opf:manifest>
  <opf:spine>
    <opf:itemref idref="header" linear="yes"/>
    <opf:itemref idref="section0" linear="yes"/>
  </opf:spine>
</opf:package>
"#,
        title = xml_escape(&doc.metadata.title),
        lang = xml_escape(&doc.metadata.language),
        creator = xml_escape(&doc.metadata.creator),
        subject = xml_escape(&doc.metadata.subject),
        keywords = xml_escape(&doc.metadata.keywords),
        created = xml_escape(&doc.metadata.created_date),
        modified = xml_escape(&doc.metadata.modified_date),
        readonly = if doc.metadata.read_only { "1" } else { "0" },
        bin_items = bin_items,
    )
}

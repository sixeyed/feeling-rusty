use sepval::{Dialect, Writer};

fn written(rows: &[&[&str]]) -> String {
    let mut writer = Writer::new(Vec::new());
    for row in rows {
        writer.write_record(row.iter()).unwrap();
    }
    String::from_utf8(writer.into_inner()).unwrap()
}

#[test]
fn plain_fields_are_written_bare() {
    assert_eq!(written(&[&["a", "b"], &["c", ""]]), "a,b\nc,\n");
}

#[test]
fn fields_that_need_it_are_quoted() {
    assert_eq!(
        written(&[&["a,b", "say \"hi\"", "two\nlines", " padded "]]),
        "\"a,b\",\"say \"\"hi\"\"\",\"two\nlines\",\" padded \"\n"
    );
}

#[test]
fn what_is_written_reads_back_the_same() {
    let rows: &[&[&str]] = &[
        &["id", "note"],
        &["1", "plain"],
        &["2", "with, comma"],
        &["3", "with \"quotes\""],
        &["4", ""],
    ];
    let records = sepval::parse_str(&written(rows)).unwrap();
    for (record, row) in records.iter().zip(rows) {
        assert_eq!(record.fields(), *row);
    }
}

#[test]
fn tsv_writer_quotes_tabs_not_commas() {
    let mut writer = Writer::with_dialect(Vec::new(), Dialect::tsv());
    writer.write_record(["a,b", "c\td"]).unwrap();
    writer.flush().unwrap();
    assert_eq!(writer.into_inner(), b"a,b\t\"c\td\"\n");
}

use crate::vfs::norm_path;

pub fn row_names_def(row: &str, def_path: &str) -> bool {
    let row = norm_path(row.trim());
    let row = row.trim_matches('/');
    let row = row.strip_prefix("chars/").unwrap_or(row);
    if row.is_empty() {
        return false;
    }
    let def = norm_path(def_path);
    let ends = |path: &str, tail: &str| path == tail || path.ends_with(&format!("/{tail}"));
    if row.ends_with(".def") {
        return ends(&def, row);
    }
    let last = row.rsplit('/').next().unwrap_or(row);
    ends(&def, &format!("{row}/{last}.def"))
        || def.rsplit_once('/').is_some_and(|(dir, _)| ends(dir, row))
}

#[cfg(test)]
mod tests {
    use super::row_names_def;

    #[test]
    fn a_folder_row_names_the_def_with_the_folder_name() {
        assert!(row_names_def("kfm", "chars/kfm/kfm.def"));
        assert!(row_names_def("KFM", "pack-1/Chars/KFM/kfm.def"));
        assert!(row_names_def("chars/kfm", "kfm/kfm.def"));
        assert!(row_names_def("kfm/", "chars/kfm/kfm720.def"));
    }

    #[test]
    fn an_explicit_def_row_names_only_that_def() {
        assert!(row_names_def("kfm/kfm720.def", "chars/kfm/kfm720.def"));
        assert!(!row_names_def("kfm/kfm720.def", "chars/kfm/kfm.def"));
        assert!(row_names_def("kfm\\kfm720.def", "chars/kfm/kfm720.def"));
    }

    #[test]
    fn similar_names_do_not_match() {
        assert!(!row_names_def("kfm", "chars/kfm2/kfm2.def"));
        assert!(!row_names_def("ryu", "chars/evilryu/evilryu.def"));
        assert!(!row_names_def("", "chars/kfm/kfm.def"));
    }
}

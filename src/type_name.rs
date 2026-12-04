use laravel::db::Driver;

pub fn normalize_type_name(driver: Driver, type_name: &str) -> String {
    match driver {
        Driver::Sqlite => sqlite_type_name(type_name),
        Driver::Postgres => postgres_type_name(type_name),
        _ => mysql_type_name(type_name),
    }
}

pub fn column_type(driver: Driver, type_name: &str) -> String {
    if driver == Driver::Sqlite {
        return type_name.to_ascii_lowercase();
    }

    type_name.to_owned()
}

fn sqlite_type_name(type_name: &str) -> String {
    let lowered = type_name.to_ascii_lowercase();
    let token = lowered
        .trim_start_matches('(')
        .split('(')
        .next()
        .unwrap_or_default();

    if token == "0" {
        return String::new();
    }

    token.to_owned()
}

fn mysql_type_name(type_name: &str) -> String {
    type_name
        .trim()
        .split(['(', ' '])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn postgres_type_name(type_name: &str) -> String {
    let type_name = type_name.trim();

    if let Some(element) = type_name.strip_suffix("[]") {
        return format!("_{}", postgres_type_name(element));
    }

    let without_modifiers = without_parentheses(type_name);

    let internal = match without_modifiers.as_str() {
        "bigint" => "int8",
        "integer" => "int4",
        "smallint" => "int2",
        "boolean" => "bool",
        "character varying" => "varchar",
        "character" => "bpchar",
        "double precision" => "float8",
        "real" => "float4",
        "timestamp without time zone" => "timestamp",
        "timestamp with time zone" => "timestamptz",
        "time without time zone" => "time",
        "time with time zone" => "timetz",
        "bit varying" => "varbit",
        "\"char\"" => "char",
        name if name.starts_with("interval") => "interval",
        name => return unqualified(name),
    };

    internal.to_owned()
}

fn without_parentheses(type_name: &str) -> String {
    let mut stripped = String::with_capacity(type_name.len());
    let mut depth = 0usize;

    for character in type_name.chars() {
        match character {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => stripped.push(character),
            _ => {}
        }
    }

    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn unqualified(type_name: &str) -> String {
    let name = if type_name.ends_with('"') {
        type_name
            .trim_end_matches('"')
            .rsplit_once('"')
            .map_or(type_name, |(_, name)| name)
    } else {
        type_name
            .rsplit_once('.')
            .map_or(type_name, |(_, name)| name)
    };

    name.trim_matches('"').to_owned()
}

#[cfg(test)]
mod tests {
    use super::normalize_type_name;
    use laravel::db::Driver;

    #[test]
    fn it_reads_the_declared_sqlite_type_as_php_does() {
        assert_eq!(normalize_type_name(Driver::Sqlite, "varchar"), "varchar");
        assert_eq!(normalize_type_name(Driver::Sqlite, "TINYINT(1)"), "tinyint");
        assert_eq!(
            normalize_type_name(Driver::Sqlite, "numeric(8, 2)"),
            "numeric"
        );
        assert_eq!(normalize_type_name(Driver::Sqlite, ""), "");
        assert_eq!(normalize_type_name(Driver::Sqlite, "0"), "");
    }

    #[test]
    fn it_reads_the_mysql_data_type_from_the_column_type() {
        assert_eq!(
            normalize_type_name(Driver::MySql, "bigint unsigned"),
            "bigint"
        );
        assert_eq!(
            normalize_type_name(Driver::MySql, "varchar(255)"),
            "varchar"
        );
        assert_eq!(normalize_type_name(Driver::MySql, "tinyint(1)"), "tinyint");
        assert_eq!(
            normalize_type_name(Driver::MySql, "enum('a','b c')"),
            "enum"
        );
        assert_eq!(
            normalize_type_name(Driver::MySql, "int unsigned zerofill"),
            "int"
        );
        assert_eq!(
            normalize_type_name(Driver::MariaDb, "decimal(8,2)"),
            "decimal"
        );
    }

    #[test]
    fn it_reads_the_postgres_type_name_from_the_formatted_type() {
        let cases = [
            ("bigint", "int8"),
            ("integer", "int4"),
            ("smallint", "int2"),
            ("boolean", "bool"),
            ("character varying(255)", "varchar"),
            ("character varying", "varchar"),
            ("character(8)", "bpchar"),
            ("double precision", "float8"),
            ("real", "float4"),
            ("numeric(8,2)", "numeric"),
            ("timestamp(0) without time zone", "timestamp"),
            ("timestamp with time zone", "timestamptz"),
            ("time(0) without time zone", "time"),
            ("time with time zone", "timetz"),
            ("bit varying(4)", "varbit"),
            ("interval year to month", "interval"),
            ("\"char\"", "char"),
            ("text", "text"),
            ("jsonb", "jsonb"),
            ("uuid", "uuid"),
            ("integer[]", "_int4"),
            ("character varying(20)[]", "_varchar"),
            ("public.mood", "mood"),
            ("\"Mood\"", "Mood"),
            ("other.\"Mood.Kind\"", "Mood.Kind"),
        ];

        for (formatted, expected) in cases {
            assert_eq!(
                normalize_type_name(Driver::Postgres, formatted),
                expected,
                "{formatted}"
            );
        }
    }
}

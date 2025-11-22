use json_escape::unescape;

#[derive(Debug)]
pub(crate) struct InfoEntry {
    pub key: String,
    pub value: String,
}

pub(crate) fn parse(info: &str) -> Result<Vec<InfoEntry>, Box<dyn std::error::Error>> {
    if info.is_empty() {
        return Err("info string is empty".into());
    }
    let neg_prompt_start = info.find("Negative prompt: ");
    if neg_prompt_start.is_none() {
        return Ok(vec![InfoEntry {
            key: "Positive prompt".to_string(),
            value: info.to_string(),
        }]);
    }
    let neg_prompt_start = neg_prompt_start.unwrap();
    let (positive_prompt, info) = info.split_at(neg_prompt_start);
    let rest_info = &info["Negative prompt: ".len()..];

    let mut res = vec![InfoEntry {
        key: "Positive prompt".to_string(),
        value: positive_prompt.trim_end().to_string(),
    }];

    let rest_info_start = rest_info.find("Steps: ");
    if rest_info_start.is_none() {
        return Ok(res
            .into_iter()
            .chain(vec![InfoEntry {
                key: "Negative prompt".to_string(),
                value: rest_info.to_string(),
            }])
            .collect());
    }
    let rest_info_start = rest_info_start.unwrap();
    let (negative_prompt, rest_info) = rest_info.split_at(rest_info_start);
    res.push(InfoEntry {
        key: "Negative prompt".to_string(),
        value: negative_prompt.trim_end().to_string(),
    });

    res.extend(parse_rest_info(rest_info));
    Ok(res)
}

fn parse_rest_info(rest_info: &str) -> Vec<InfoEntry> {
    let mut res = vec![];
    let mut last_comma_ind = -1;
    let mut comma_ind = -1;
    let mut colon_ind = 0;
    let mut in_quote = false;
    for (i, c) in rest_info.chars().enumerate() {
        if c == '"' {
            in_quote = !in_quote;
        } else if in_quote {
            continue;
        } else if c == ',' {
            comma_ind = i as i32;
        } else if c == ':' {
            if colon_ind != 0 {
                let key = rest_info[(last_comma_ind + 1) as usize..colon_ind as usize].trim();
                let value = rest_info[(colon_ind + 1) as usize..comma_ind as usize].trim();
                let mut info_entry = InfoEntry {
                    key: key.trim_matches('"').to_string(),
                    value: value.trim_matches('"').to_string(),
                };
                if key.starts_with("\"") && key.ends_with("\"") {
                    let decode_res = unescape(&info_entry.key).decode_utf8();
                    if let Ok(decoded_key) = decode_res {
                        info_entry.key = decoded_key.to_string()
                    }
                }
                if value.starts_with("\"") && value.ends_with("\"") {
                    let decode_res = unescape(&info_entry.value).decode_utf8();
                    if let Ok(decoded_value) = decode_res {
                        info_entry.value = decoded_value.to_string()
                    }
                }
                res.push(info_entry);
            }
            last_comma_ind = comma_ind;
            colon_ind = i as i32;
        }
    }
    if last_comma_ind < 0
        || last_comma_ind as usize >= rest_info.len()
        || colon_ind < 0
        || colon_ind as usize >= rest_info.len()
    {
        return res;
    }
    let key = rest_info[(last_comma_ind + 1) as usize..colon_ind as usize].trim();
    let value = rest_info[(colon_ind + 1) as usize..].trim();
    res.push(InfoEntry {
        key: key.to_string(),
        value: value.to_string(),
    });
    res
}

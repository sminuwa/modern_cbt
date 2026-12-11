use serde_json::{Value, json};

/// Match PHP `ApiPagination::perPage` (default 15, max 100 unless overridden).
pub fn per_page(requested: Option<u32>, default: u32, max: u32) -> usize {
    requested.unwrap_or(default).clamp(1, max) as usize
}

pub fn page(requested: Option<u32>) -> usize {
    requested.unwrap_or(1).max(1) as usize
}

/// PHP-compatible list meta: `{ current_page, last_page, per_page, total, from, to }`.
pub fn meta(page: usize, per_page: usize, total: usize) -> Value {
    let last_page = if total == 0 {
        1
    } else {
        total.div_ceil(per_page).max(1)
    };
    let start = page.saturating_sub(1).saturating_mul(per_page);
    let (from, to) = if total == 0 || start >= total {
        (Value::Null, Value::Null)
    } else {
        let end = (start + per_page).min(total);
        (json!(start + 1), json!(end))
    };
    json!({
        "current_page": page,
        "last_page": last_page,
        "per_page": per_page,
        "total": total,
        "from": from,
        "to": to,
    })
}

/// Slice an in-memory collection and return `(page_items, meta)`.
pub fn paginate_vec<T>(items: Vec<T>, page: usize, per_page: usize) -> (Vec<T>, Value) {
    let total = items.len();
    let start = page.saturating_sub(1).saturating_mul(per_page);
    let page_items: Vec<T> = items.into_iter().skip(start).take(per_page).collect();
    let meta = meta(page, per_page, total);
    (page_items, meta)
}

pub fn envelope(data: Value, meta: Value) -> Value {
    json!({ "data": data, "meta": meta })
}

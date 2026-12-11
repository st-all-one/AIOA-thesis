//! Projections are registered by id. Unknown ids fail loud with the closed set.
//! `trace` reads the policy sealed into the AST, never a mutable ambient one.

use crate::billing::api::{AppError, DomainEvent, InvoiceDoc, Node};
use crate::fnv::{fnv1a_32, hex8};
use crate::json::Json;

pub(crate) struct ProjectionContext<'a> {
    pub(crate) doc: &'a InvoiceDoc,
    pub(crate) event: &'a DomainEvent,
    pub(crate) at: &'a str,
    pub(crate) actor: &'a str,
}

pub(crate) struct Projection {
    pub(crate) id: &'static str,
    pub(crate) run: fn(&ProjectionContext<'_>) -> Result<Json, AppError>,
}

fn json_projection(context: &ProjectionContext<'_>) -> Result<Json, AppError> {
    let lines: &[crate::billing::api::LineDoc] = context.doc.lines();
    let mut value = Json::obj();
    value.push("projection", Json::str("json"));
    value.push("data", context.doc.to_json());
    value.push(
        "descriptions",
        Json::arr(
            lines
                .iter()
                .map(|line| Json::str(line.description()))
                .collect(),
        ),
    );
    Ok(value)
}

fn summary_projection(context: &ProjectionContext<'_>) -> Result<Json, AppError> {
    let mut lines = 0i64;
    let mut total = 0i64;
    let mut skus = Vec::new();
    let mut kind = "";
    context.doc.walk(&mut |node| match node {
        Node::Invoice(doc) => kind = doc.kind(),
        Node::Line(line) => {
            lines += 1;
            total += line.amount_minor();
            skus.push(Json::str(line.sku()));
        }
    });
    let mut value = Json::obj();
    value.push("projection", Json::str("summary"));
    value.push("kind", Json::str(kind));
    value.push("number", Json::str(context.doc.number()));
    value.push("astLines", Json::num(context.doc.lines().len() as i64));
    value.push("lines", Json::num(lines));
    value.push("totalMinor", Json::num(total));
    value.push("skus", Json::arr(skus));
    Ok(value)
}

fn semantic_projection(context: &ProjectionContext<'_>) -> Result<Json, AppError> {
    // Um SemanticNode por nó da AST selada: id e natureza derivados da posição
    // no walk() e do kind, nome e valor legíveis, idioma fixo. `status` e
    // `alternative` são opcionais porque a AST não carrega mídia nem estado.
    // O ator nunca entra: a projeção não lê contexto externo.
    let mut nodes = Vec::new();
    let mut index = 0usize;
    context.doc.walk(&mut |node| match node {
        Node::Invoice(doc) => {
            let mut item = Json::obj();
            item.push("id", Json::str(format!("invoice:{}", index)));
            item.push("name", Json::str("Fatura"));
            item.push("nature", Json::str(doc.kind()));
            item.push("value", Json::str(doc.number()));
            item.push("lang", Json::str("pt-BR"));
            nodes.push(item);
            index += 1;
        }
        Node::Line(line) => {
            let mut item = Json::obj();
            item.push("id", Json::str(format!("line:{}", index)));
            item.push("name", Json::str("Item"));
            item.push("nature", Json::str(line.kind()));
            item.push("value", Json::str(line.sku()));
            item.push("lang", Json::str("pt-BR"));
            nodes.push(item);
            index += 1;
        }
    });
    let mut value = Json::obj();
    value.push("projection", Json::str("semantic"));
    value.push("nodes", Json::arr(nodes));
    Ok(value)
}

fn trace_projection(context: &ProjectionContext<'_>) -> Result<Json, AppError> {
    let policy = context.doc.policy();
    let mut value = Json::obj();
    value.push("projection", Json::str("trace"));
    value.push("event", Json::str(context.event.kind()));
    value.push("at", Json::str(context.at));
    if policy.actor_hash && policy.redact_pii {
        value.push("actorHash", Json::str(hex8(fnv1a_32(context.actor.as_bytes()))));
    }
    value.push("policy", Json::str(policy.id));
    Ok(value)
}

pub(crate) const PROJECTIONS: &[Projection] = &[
    Projection {
        id: "json",
        run: json_projection,
    },
    Projection {
        id: "summary",
        run: summary_projection,
    },
    Projection {
        id: "trace",
        run: trace_projection,
    },
    Projection {
        id: "semantic",
        run: semantic_projection,
    },
];

pub(crate) fn projection_options() -> Vec<String> {
    PROJECTIONS
        .iter()
        .map(|projection| projection.id.to_string())
        .collect()
}

pub(crate) fn project(
    id: &str,
    context: &ProjectionContext<'_>,
) -> Result<Json, AppError> {
    let Some(projection) = PROJECTIONS.iter().find(|projection| projection.id == id) else {
        return Err(AppError::unmatched(
            "projection",
            id,
            &projection_options(),
        ));
    };
    (projection.run)(context)
}

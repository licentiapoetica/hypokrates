use std::{borrow::Cow, path::Path};

use hypokrates_core::protocol::{
    AttachmentInfoView, CoreEvent, RpcError, SendAttachmentRequest, SendGalleryRequest,
};
use specta::{
    Format, FormatError, Types,
    datatype::{DataType, NamedReference, NamedReferenceType, Reference},
};

struct ProtocolFormat;

impl Format for ProtocolFormat {
    fn map_types(&'_ self, types: &Types) -> Result<Cow<'_, Types>, FormatError> {
        let mut output = specta_serde::Format.map_types(types)?.into_owned();
        output.for_each_named_mut(|ty| {
            if let Some(dt) = &mut ty.ty {
                require_fields(dt);
            }
        });
        Ok(Cow::Owned(output))
    }

    /// Inline types are RPC params, so serde decides which fields may be left out.
    fn map_type<'a>(
        &'a self,
        types: &'a Types,
        dt: &'a DataType,
    ) -> Result<Cow<'a, DataType>, FormatError> {
        specta_serde::Format.map_type(types, dt)
    }
}

fn require_fields(dt: &mut DataType) {
    match dt {
        DataType::Struct(value) => require_named_fields(&mut value.fields),
        DataType::Enum(value) => {
            for (_, variant) in &mut value.variants {
                require_named_fields(&mut variant.fields);
            }
        }
        _ => {}
    }
}

fn require_named_fields(fields: &mut specta::datatype::Fields) {
    if let specta::datatype::Fields::Named(fields) = fields {
        for (_, field) in &mut fields.fields {
            field.optional = false;
        }
    }
}

/// Results are serialized whole, so every field is present even where serde would accept it missing.
fn result_type(types: &Types, dt: &DataType) -> Result<DataType, FormatError> {
    match dt {
        DataType::Nullable(inner) => {
            return Ok(DataType::Nullable(Box::new(result_type(types, inner)?)));
        }
        DataType::Reference(Reference::Named(NamedReference {
            inner: NamedReferenceType::Inline { dt, .. },
            ..
        })) => return result_type(types, dt),
        _ => {}
    }
    let mut dt = specta_serde::Format.map_type(types, dt)?.into_owned();
    require_fields(&mut dt);
    Ok(dt)
}

fn render_result(
    exporter: &specta_typescript::FrameworkExporter<'_>,
    dt: &DataType,
) -> Result<String, specta_typescript::Error> {
    match dt {
        DataType::Reference(_) => exporter.reference(dt),
        DataType::Nullable(inner) => Ok(format!("{} | null", render_result(exporter, inner)?)),
        dt => specta_typescript::primitives::inline(exporter, exporter.types, dt),
    }
}

fn render(
    exporter: &specta_typescript::FrameworkExporter<'_>,
    dt: &DataType,
) -> Result<String, specta_typescript::Error> {
    match dt {
        DataType::Reference(_) => exporter.reference(dt),
        DataType::Nullable(inner) => Ok(format!("{} | null", render(exporter, inner)?)),
        dt => exporter.inline(dt),
    }
}

fn camel_case(snake: &str) -> String {
    let mut out = String::with_capacity(snake.len());
    let mut upper = false;
    for character in snake.chars() {
        if character == '_' {
            upper = true;
        } else if upper {
            out.extend(character.to_uppercase());
            upper = false;
        } else {
            out.push(character);
        }
    }
    out
}

/// The `Rpc` type, its wire map and `createRpc`, after the exported types.
fn rpc_client(
    mut exporter: specta_typescript::FrameworkExporter<'_>,
    routes: &[(&'static str, Vec<hypokrates_core::api::Route>)],
) -> Result<Cow<'static, str>, specta_typescript::Error> {
    let mut api_lines = Vec::new();
    let mut wire_lines = Vec::new();
    let mut client_lines = Vec::new();
    for (domain, methods) in routes {
        api_lines.push(format!("  {domain}: {{"));
        client_lines.push(format!("    {domain}: {{"));
        for route in methods {
            let name = camel_case(route.method);
            let wire = format!("{domain}.{}", route.method);
            let path = format!("Rpc['{domain}']['{name}']");
            let params = render(&exporter, &route.params)?;
            let ok = render_result(&exporter, &route.ok)?;
            let empty = exporter.inline(&route.params)? == "Record<string, never>";
            let (optional, default) = if empty { ("?", " = {}") } else { ("", "") };
            api_lines.push(format!(
                "    {name}: (params{optional}: {params}) => Promise<{ok}>;"
            ));
            wire_lines.push(format!("  '{wire}': {path};"));
            client_lines.push(format!(
                "      {name}: (params{default}) => call('{wire}', params) as ReturnType<{path}>,"
            ));
        }
        api_lines.push("  };".to_owned());
        client_lines.push("    },".to_owned());
    }
    let out = format!(
        "{}\n/** The core's methods by domain. */\nexport type Rpc = {{\n{}\n}};\n\n\
         type RpcMethod = (params: never) => Promise<unknown>;\n\n\
         export type RpcParams<M extends RpcMethod> = NonNullable<Parameters<M>[0]>;\n\n\
         export type RpcResult<M extends RpcMethod> = Awaited<ReturnType<M>>;\n\n\
         /** Each method by its wire name, for code that speaks the wire format. */\n\
         export type RpcMethods = {{\n{}\n}};\n\n\
         export type RpcCall = (method: keyof RpcMethods, params: unknown) => Promise<unknown>;\n\n\
         /** Binds every method to `call` on its wire name. */\n\
         export function createRpc(call: RpcCall): Rpc {{\n  return {{\n{}\n  }};\n}}\n",
        exporter.render_types()?,
        api_lines.join("\n"),
        wire_lines.join("\n"),
        client_lines.join("\n"),
    );
    Ok(Cow::Owned(out))
}

fn main() -> Result<(), FormatError> {
    let mut args = std::env::args().skip(1);
    let check = match (args.next(), args.next()) {
        (None, None) => false,
        (Some(arg), None) if arg == "--check" => true,
        _ => return Err("usage: generate-types [--check]".into()),
    };

    let mut types = Types::default()
        .register::<RpcError>()
        .register::<CoreEvent>()
        .register::<AttachmentInfoView>()
        .register::<SendAttachmentRequest>()
        .register::<SendGalleryRequest>()
        .register::<hypokrates_model::markdown::ComposerContent>()
        .register::<hypokrates_model::markdown::ComposerPill>()
        .register::<hypokrates_model::emote_picker::EmoteRecentsInput>()
        .register::<hypokrates_model::emote_picker::EmoteRecents>()
        .register::<hypokrates_model::search_query::ParsedQuery>()
        .register::<hypokrates_model::matrix_link::MatrixLink>()
        .register::<hypokrates_model::matrix_link::ViaSplit>()
        .register::<hypokrates_model::matrix_link::JoinAddress>()
        .register::<hypokrates_model::bot_commands::BotCommand>()
        .register::<hypokrates_model::bot_commands::BotCommandDescription>()
        .register::<hypokrates_model::bot_commands::BotCommandMatch>()
        .register::<hypokrates_model::bot_commands::ArgumentDraft>()
        .register::<hypokrates_model::bot_commands::InvocationResult>()
        .register::<hypokrates_model::notifications::PushNotification>()
        .register::<hypokrates_model::notifications::WebPushValidation>()
        .register::<hypokrates_model::notifications::PushAlert>()
        .register::<hypokrates_model::member_look::MemberLookEdit>()
        .register::<hypokrates_model::slash::SlashParse>()
        .register::<hypokrates_model::mfm::MfmColor>()
        .register::<hypokrates_model::mfm::MfmUnixtime>()
        .register::<hypokrates_model::mfm::ZonedInstant>()
        .register::<hypokrates_model::spaces::HierarchySection>()
        .register::<hypokrates_model::spaces::JoinCandidate>()
        .register::<hypokrates_model::spaces::LobbyAction>()
        .register::<hypokrates_model::spaces::SectionInputs>()
        .register::<hypokrates_model::spaces::ChildOrderOverride>()
        .register::<hypokrates_model::spaces::SuggestedOverride>()
        .register::<hypokrates_model::space_graph::SpaceRoomInput>()
        .register::<hypokrates_model::space_graph::SpaceLeaveOrder>()
        .register::<hypokrates_model::space_order::ChildOrder>()
        .register::<hypokrates_model::sidebar::LayoutRef>()
        .register::<hypokrates_model::sidebar::DropInstruction>()
        .register::<hypokrates_model::event_preview::EventPreview>()
        .register::<hypokrates_model::power_levels::PermissionGroup>()
        .register::<hypokrates_model::search_filter::ResolvedQuery>()
        .register::<hypokrates_model::search_filter::SearchDirectory>()
        .register::<hypokrates_model::search_filter::TargetSuggestion>();
    let mut routes = hypokrates_core::api::routes(&mut types);
    let formatted = ProtocolFormat.map_types(&types)?;
    for (_, methods) in &mut routes {
        for route in methods {
            route.ok = result_type(&formatted, &route.ok)?;
        }
    }
    let output = specta_typescript::Exporter::from(specta_typescript::Typescript::default())
        .framework_runtime(move |exporter| rpc_client(exporter, &routes))
        .export(&types, ProtocolFormat)?;
    let output = format!(
        "{}\n",
        output
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
    );
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/generated/protocol.ts");

    if check {
        if std::fs::read_to_string(&path).ok().as_deref() != Some(output.as_str()) {
            return Err(
                "generated protocol is missing or stale; run `mise run generate:types`".into(),
            );
        }
    } else {
        std::fs::write(path, output)?;
    }

    Ok(())
}

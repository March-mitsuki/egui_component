const identifier = /[A-Za-z_][A-Za-z_0-9]*/;
const name = /[A-Za-z_][A-Za-z_0-9-]*/;
const dottedName = /[A-Za-z_][A-Za-z_0-9-]*(\.[A-Za-z_][A-Za-z_0-9-]*)*/;
// A segment may be indexed, as in shadow.offset[1].
const attributeName =
  /[A-Za-z_][A-Za-z_0-9-]*(\[[0-9]+\])?(\.[A-Za-z_][A-Za-z_0-9-]*(\[[0-9]+\])?)*/;
const path = /[A-Za-z_][A-Za-z_0-9]*(\.[A-Za-z_][A-Za-z_0-9]*)*/;
const builtin = /\$[A-Za-z_][A-Za-z_0-9]*(\.[A-Za-z_0-9-]+)*/;
const theme = /\$theme(\.[A-Za-z_][A-Za-z_0-9]*)+/;
const entity = /&(amp|lt|gt|quot|apos);/;
const number = /-?[0-9][0-9_]*(\.[0-9_]*)?([eE][+-]?[0-9][0-9_]*)?(i8|u8|i32|i64|f32)?/;

function entries(entry) {
  return seq("{", optional(seq(entry, repeat(seq(",", entry)), optional(","))), "}");
}

function attributeValue($, quote, text) {
  return seq(quote, repeat(choice(
    $.interpolation,
    $.entity,
    alias(token.immediate(theme), $.builtin_reference),
    token.immediate(choice(text, "{", "&", "$")),
  )), token.immediate(quote));
}

// Expression tokens are shared by bindings, directives, and event handlers.
// The runtime handles operator placement, typing, and name resolution.
function expressionValue($, quote, ...strings) {
  return seq(quote, repeat(choice(
    $._expression_token,
    alias($.encoded_string, $.expression_string),
    ...strings,
  )), quote);
}

function expressionString($, quote) {
  return seq(quote, repeat(choice(
    $.interpolation, $.entity, $.escape,
    token.immediate(choice(/[^'"<{&\\]+/, "{", "&")),
  )), token.immediate(prec(1, quote)));
}

module.exports = grammar({
  name: "ecml",

  extras: $ => [/\s/, $.comment],

  rules: {
    document: $ => seq(repeat(choice($.import_statement, $.props_definition, $.slots_definition)), $.element),

    comment: _ => token(seq("<!--", /([^-]|-+[^->])*?-*/, "-->")),

    import_statement: $ => seq("import", field("name", $.component_name), "from", field("path", $.string)),
    component_name: _ => name,

    props_definition: $ => seq("define", "Props", entries($.prop)),
    prop: $ => seq(field("name", $.prop_name), ":", field("type", $._prop_type),
      optional(seq("=", field("default", $._default_value)))),
    prop_name: _ => identifier,

    _prop_type: $ => choice(
      $.type_name,
      seq("&", "mut", $.type_name),
      seq("fn", "(", ")"),
      seq(choice("Row", "List"), "<", $.binding, ">"),
    ),
    type_name: _ => identifier,

    _default_value: $ => choice($.string, $.number, $.boolean, $.none, $.builtin_reference, $.binding),
    string: _ => token(choice(/"[^"\n]*"/, /'[^'\n]*'/)),

    slots_definition: $ => seq("define", "Slots", entries($.slot_name)),
    slot_name: _ => identifier,

    element: $ => choice(
      $.self_closing_tag,
      seq($.start_tag, repeat(choice($.element, $.interpolation, $.entity, $._text)), $.end_tag),
    ),
    start_tag: $ => seq("<", field("name", $.tag_name), repeat($._attribute), ">"),
    self_closing_tag: $ => seq("<", field("name", $.tag_name), repeat($._attribute), "/>"),
    end_tag: $ => seq("</", field("name", $.tag_name), ">"),
    tag_name: _ => choice(name, /x-[A-Za-z_0-9-]*(\.[A-Za-z_][A-Za-z_0-9-]*)+/),

    _attribute: $ => choice($.attribute, $.directive, $.bound_attribute, $.event_attribute, $.slot_attribute),
    attribute: $ => seq($.attribute_name, optional(seq("=", $.attribute_value))),
    attribute_name: _ => attributeName,
    attribute_value: $ => choice(
      attributeValue($, '"', /[^"<{&$]+/),
      attributeValue($, "'", /[^'<{&$]+/),
    ),

    directive: $ => seq($.directive_name, optional(seq("=", $.expression_value))),
    directive_name: _ => token(prec(1, /e-[A-Za-z_0-9-]+(\.[A-Za-z_][A-Za-z_0-9-]*)*/)),
    bound_attribute: $ => seq($.bound_name, "=", $.expression_value),
    bound_name: _ => token(seq(":", attributeName)),
    event_attribute: $ => seq($.event_name, "=", $.expression_value),
    event_name: _ => token(seq("@", dottedName)),
    slot_attribute: _ => token(seq("#", dottedName)),

    expression_value: $ => choice(
      expressionValue($, '"', alias($.single_quoted_expression, $.expression_string)),
      expressionValue($, "'"),
    ),
    single_quoted_expression: $ => expressionString($, "'"),
    encoded_string: $ => expressionString($, "&apos;"),
    escape: _ => token.immediate(seq("\\", /[\\'"]/)),

    _expression_token: $ => choice(
      $.binding, $.builtin_reference, $.number, $.boolean, $.none, $.operator, "in",
    ),
    interpolation: $ => seq("{{", $.binding, "}}"),
    binding: _ => path,
    builtin_reference: _ => builtin,
    number: _ => number,
    boolean: _ => choice("true", "false"),
    none: _ => "none",
    operator: _ => choice("!", "&&", "&amp;&amp;", "||", "?", ":"),
    entity: _ => token.immediate(entity),
    _text: _ => token.immediate(choice(/[^<{&]+/, "{", "&")),
  },
});

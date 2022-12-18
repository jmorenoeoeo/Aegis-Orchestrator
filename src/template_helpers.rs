# Server-Side Templating

Carrier includes server-side template helpers for outbound text and HTML content:

- `template.render_text(template, context)`
- `template.render_html(template, context)`

Both helpers accept a `String` template plus a typed Carrier value used as the render context. The
context can be a record, model-shaped value, object literal, list-containing type, or other
serializable Carrier value.

Templates use a strict Handlebars-style syntax:

- `{{field}}` for field lookup
- `{{nested.field}}` for nested lookup
- `{{#if value}}...{{else}}...{{/if}}` for conditionals
- `{{#each items}}...{{/each}}` for loops

Behavior:

- `template.render_html(...)` escapes HTML by default.
- `template.render_text(...)` renders raw text with no HTML escaping.
- missing fields fail clearly at render time
- invalid literal templates fail during semantic analysis
- invalid dynamic templates fail at runtime with `invalid_template`

## Email Example

```carrier
type EmailLineItem {
  name: String
  quantity: Int
}

type ReceiptEmailContext {
  customer_name: String
  items: EmailLineItem[]
  support_email: String
}

fn render_receipt_email(context: ReceiptEmailContext) -> String {
  return template.render_html(
    "<h1>Thanks, {{customer_name}}</h1><ul>{{#each items}}<li>{{name}} x {{quantity}}</li>{{/each}}</ul><p>Questions? {{support_email}}</p>",
    context,
  )
}
```

`render_html` is the right default for email markup because `{{...}}` output is escaped.

## SMS Example

```carrier
type SmsContext {
  first_name: String
  slot_label: String
  reply_code: String?
}

fn render_sms(context: SmsContext) -> String {
  return template.render_text(
    "Hi {{first_name}}, your appointment is {{slot_label}}.{{#if reply_code}} Reply {{reply_code}} to confirm.{{/if}}",
    context,
  )
}
```

`render_text` is useful for SMS, plain-text email bodies, CLI output, and generated report text.

## Invoice Example

```carrier
type InvoiceLine {
  description: String
  amount: String
}

type InvoiceContext {
  invoice_number: String
  customer_name: String
  lines: InvoiceLine[]
  note: String?
}

fn render_invoice(context: InvoiceContext) -> String {
  return template.render_html(
    "<article><h1>Invoice {{invoice_number}}</h1><p>Bill to {{customer_name}}</p><table>{{#each lines}}<tr><td>{{description}}</td><td>{{amount}}</td></tr>{{/each}}</table>{{#if note}}<p>{{note}}</p>{{/if}}</article>",
    context,
  )
}
```

## Notes

- Keep reusable outbound content in typed helper functions instead of handwritten string assembly.
- Prefer literal templates when possible so syntax errors fail before Rust generation.
- Optional fields work well with `#if` blocks because `null` behaves as false.

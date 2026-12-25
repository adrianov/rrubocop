render inline: "<div>foo</div>"
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RenderInline: Prefer using a template over inline rendering.
render inline: "erb", type: :erb
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RenderInline: Prefer using a template over inline rendering.
render("inline" => "<div>foo</div>")
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RenderInline: Prefer using a template over inline rendering.

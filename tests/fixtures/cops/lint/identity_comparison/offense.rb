foo.object_id == bar.object_id
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/IdentityComparison: Use `equal?` instead of `==` when comparing `object_id`.
foo.object_id != baz.object_id
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/IdentityComparison: Use `!equal?` instead of `!=` when comparing `object_id`.
::A.object_id == B.object_id
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/IdentityComparison: Use `equal?` instead of `==` when comparing `object_id`.
a.b.object_id == c.d.object_id
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/IdentityComparison: Use `equal?` instead of `==` when comparing `object_id`.

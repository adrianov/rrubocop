# frozen_string_literal: true

foo, _ = method_call
     ^ Style/TrailingUnderscoreVariable: Do not use trailing `_`s in parallel assignment. Prefer `foo, = method_call`.
foo, _, _ = method_call
     ^ Style/TrailingUnderscoreVariable: Do not use trailing `_`s in parallel assignment. Prefer `foo, = method_call`.
_, _ = method_call
^ Style/TrailingUnderscoreVariable: Do not use trailing `_`s in parallel assignment. Prefer `method_call`.
foo, _, = method_call
     ^ Style/TrailingUnderscoreVariable: Do not use trailing `_`s in parallel assignment. Prefer `foo, = method_call`.
(foo, _) = method_call
     ^ Style/TrailingUnderscoreVariable: Do not use trailing `_`s in parallel assignment. Prefer `(foo,) = method_call`.
_, = method_call_noop
^ Style/TrailingUnderscoreVariable: Do not use trailing `_`s in parallel assignment. Prefer `method_call_noop`.

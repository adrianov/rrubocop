x.pluck(:a).first
  ^^^^^^^^^^^^^^^ Rails/Pick: Prefer `pick(:a)` over `pluck(:a).first`.

x.pluck(:a, :b).first
  ^^^^^^^^^^^^^^^^^^^ Rails/Pick: Prefer `pick(:a, :b)` over `pluck(:a, :b).first`.

x.pluck(:a)&.first
  ^^^^^^^^^^^^^^^^ Rails/Pick: Prefer `pick(:a)` over `pluck(:a)&.first`.

Model.select(:col).map(&:col)
      ^^^^^^^^^^^^^^^^^^^^^^^ Rails/SelectMap: Use `pluck(:col)` instead of `select` with `map`.
Model.select(:col).collect(&:col)
      ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/SelectMap: Use `pluck(:col)` instead of `select` with `collect`.
Model.select('col').map(&:col)
      ^^^^^^^^^^^^^^^^^^^^^^^^ Rails/SelectMap: Use `pluck(:col)` instead of `select` with `map`.
Model.includes(:x).select(:col).map(&:col)
                   ^^^^^^^^^^^^^^^^^^^^^^^ Rails/SelectMap: Use `pluck(:col)` instead of `select` with `map`.

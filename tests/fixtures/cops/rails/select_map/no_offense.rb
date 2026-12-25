Model.select(:col).map(&:other)
Model.select(:col, :other).map(&:col)
Model.pluck(:col)
Model.select(:col).map { |m| m.col }
Model.where(x: 1).select(:col)
records.map(&:name)
model.select(:col)

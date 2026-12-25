arr.reject { |x, y| x.blank? }
list.reject(&:present?)
list.select(&:blank?)
list.map(&:blank?)
foo.reject { |x| x.not_blank? }
collection.filter(:present?)
h.reject { |k, v| v.present? }
data.select { |item, idx| item.present? && idx }
records.keep_if(&:valid?)

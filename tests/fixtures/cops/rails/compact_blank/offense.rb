collection.reject(&:blank?)
           ^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank` instead.
hash.reject { |k, v| v.blank? }
     ^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank` instead.
hash.reject { |v| v.blank? }
     ^^^^^^^^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank` instead.
list.select(&:present?)
     ^^^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank` instead.
items.delete_if { |_k, v| v.blank? }
      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank!` instead.
items.keep_if(&:present?)
      ^^^^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank!` instead.
grouped.reject { |_k, v| v.blank? }
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank` instead.
list.filter { |item| item.present? }
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/CompactBlank: Use `compact_blank` instead.

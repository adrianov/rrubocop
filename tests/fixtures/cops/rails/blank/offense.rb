!foo.present?
^^^^^^^^^^^^^ Rails/Blank: Use `foo.blank?` instead of `!foo.present?`.

something unless foo.present?
          ^^^^^^^^^^^^^^^^^^^ Rails/Blank: Use `if foo.blank?` instead of `unless foo.present?`.

foo.nil? || foo.empty?
^^^^^^^^^^^^^^^^^^^^^^ Rails/Blank: Use `foo.blank?` instead of `foo.nil? || foo.empty?`.

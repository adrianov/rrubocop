!foo.blank?
^^^^^^^^^^^ Rails/Present: Use `foo.present?` instead of `!foo.blank?`.

something unless foo.blank?
          ^^^^^^^^^^^^^^^^^ Rails/Present: Use `if foo.present?` instead of `unless foo.blank?`.

!foo.nil? && !foo.empty?
^^^^^^^^^^^^^^^^^^^^^^^^ Rails/Present: Use `foo.present?` instead of `!foo.nil? && !foo.empty?`.

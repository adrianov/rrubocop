add_column :users, :active, :boolean
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ThreeStateBooleanColumn: Boolean columns should always have a default value and a `NOT NULL` constraint.
t.column :active, :boolean
^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ThreeStateBooleanColumn: Boolean columns should always have a default value and a `NOT NULL` constraint.
t.boolean :active
^^^^^^^^^^^^^^^^^ Rails/ThreeStateBooleanColumn: Boolean columns should always have a default value and a `NOT NULL` constraint.
add_column :users, :active, :boolean, default: true
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ThreeStateBooleanColumn: Boolean columns should always have a default value and a `NOT NULL` constraint.
add_column :users, :active, :boolean, null: false
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ThreeStateBooleanColumn: Boolean columns should always have a default value and a `NOT NULL` constraint.

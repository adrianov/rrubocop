# frozen_string_literal: true

Bad = Struct.new(:members, "clone", :count)
                 ^^^^^^^^ Lint/StructNewOverride: `:members` member overrides `Struct#members` and it may be unexpected.
                           ^^^^^^^ Lint/StructNewOverride: `"clone"` member overrides `Struct#clone` and it may be unexpected.
                                    ^^^^^^ Lint/StructNewOverride: `:count` member overrides `Struct#count` and it may be unexpected.
Struct.new("Name", :members, :to_s)
                   ^^^^^^^^ Lint/StructNewOverride: `:members` member overrides `Struct#members` and it may be unexpected.
                             ^^^^^ Lint/StructNewOverride: `:to_s` member overrides `Struct#to_s` and it may be unexpected.

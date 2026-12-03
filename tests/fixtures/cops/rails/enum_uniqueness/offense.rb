enum :status, { active: 0, archived: 0 }
                                     ^ Rails/EnumUniqueness: Duplicate value `0` found in `status` enum declaration.

enum :status, [:active, :archived, :active]
                                   ^^^^^^^ Rails/EnumUniqueness: Duplicate value `:active` found in `status` enum declaration.

enum status: { active: 0, archived: 0 }
                                    ^ Rails/EnumUniqueness: Duplicate value `0` found in `status` enum declaration.

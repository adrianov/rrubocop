enum status: { active: 0, archived: 1 }, _prefix: true
             ^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnumSyntax: Enum defined with keyword arguments in `status` enum declaration. Use positional arguments instead.

enum :status, { active: 0 }, _prefix: true, _suffix: true
                             ^^^^^^^ Rails/EnumSyntax: Enum defined with deprecated options in `status` enum declaration. Remove the `_` prefix.
                                            ^^^^^^^ Rails/EnumSyntax: Enum defined with deprecated options in `status` enum declaration. Remove the `_` prefix.

enum status: { active: 0 }, prefix: true
             ^^^^^^^^^^^^^ Rails/EnumSyntax: Enum defined with keyword arguments in `status` enum declaration. Use positional arguments instead.
                                    ^^^^ Rails/EnumSyntax: Enum defined with keyword arguments in `prefix` enum declaration. Use positional arguments instead.

enum status: { a: 0 }, other: { b: 1 }
             ^^^^^^^^^ Rails/EnumSyntax: Enum defined with keyword arguments in `status` enum declaration. Use positional arguments instead.
                              ^^^^^^^ Rails/EnumSyntax: Enum defined with keyword arguments in `other` enum declaration. Use positional arguments instead.

enum "status", { a: 0 }, _prefix: true
                         ^^^^^^^ Rails/EnumSyntax: Enum defined with deprecated options in `status` enum declaration. Remove the `_` prefix.

enum status: { a: 0 }, _prefix: true, _suffix: true
             ^^^^^^^^^ Rails/EnumSyntax: Enum defined with keyword arguments in `status` enum declaration. Use positional arguments instead.

expect(ability.allowed_static_roles).to contain_exactly(*AdminUser::ROLES)
                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpec/ContainExactly: Prefer `match_array` when matching array values.

it { is_expected.to contain_exactly(*array1, *array2) }
                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpec/ContainExactly: Prefer `match_array` when matching array values.

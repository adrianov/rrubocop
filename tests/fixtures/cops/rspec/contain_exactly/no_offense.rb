expect(ability.allowed_static_roles).to match_array(AdminUser::ROLES)

it { is_expected.to contain_exactly(content, *array) }

it { is_expected.to contain_exactly(1, 2, 3) }

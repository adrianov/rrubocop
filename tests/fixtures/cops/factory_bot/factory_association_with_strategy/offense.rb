factory :foo, class: 'FOOO' do
  profile { create(:profile) }
            ^^^^^^^^^^^^^^^^ FactoryBot/FactoryAssociationWithStrategy: Use an implicit, explicit or inline definition instead of hard coding a strategy for setting association within factory.
end

factory :foo do
  profile { build(:profile) }
            ^^^^^^^^^^^^^^^ FactoryBot/FactoryAssociationWithStrategy: Use an implicit, explicit or inline definition instead of hard coding a strategy for setting association within factory.

  area { create(:area) }
         ^^^^^^^^^^^^^ FactoryBot/FactoryAssociationWithStrategy: Use an implicit, explicit or inline definition instead of hard coding a strategy for setting association within factory.

  transient do
    profile { create(:profile, :qualified) }
              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ FactoryBot/FactoryAssociationWithStrategy: Use an implicit, explicit or inline definition instead of hard coding a strategy for setting association within factory.
  end
end

3.times { create :user }
  ^^^^^ FactoryBot/CreateList: Prefer create_list.
3.times.map { create :user }
        ^^^ FactoryBot/CreateList: Prefer create_list.
Array.new(3) { create :user }
      ^^^ FactoryBot/CreateList: Prefer create_list.
[create(:user), create(:user), create(:user)]
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ FactoryBot/CreateList: Prefer create_list.

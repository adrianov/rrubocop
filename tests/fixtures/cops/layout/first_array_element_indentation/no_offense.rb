expect([
         described_class.without_deleted.find_by(id: admin_user.id),
         described_class.find_by(id: admin_user.id)
       ]).to eq([nil, admin_user])

array = [
  :value
]

but_in_a_method_call([
                       :its_like_this
                     ])

func([:inline])

expect([a, b]).to eq([a, b])

expect([
         # note
         :ok
       ])

enum :status, { active: 0, archived: 1 }, prefix: true
enum :status, [:active, :archived]
enum :status, { active: 0 }
enum :status, { active: 0 }, scopes: true, default: 0
enum :status, { active: 0 }, suffix: :somewhere
enum :status, { active: 0 }, instance_methods: false

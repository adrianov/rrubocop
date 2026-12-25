class User < ActionMailer::Base
      ^^^^ Rails/MailerName: Mailer should end with `Mailer` suffix.
end

class User < ApplicationMailer
      ^^^^ Rails/MailerName: Mailer should end with `Mailer` suffix.
end

class Admin::Notifications < ApplicationMailer
      ^^^^^^^^^^^^^^^^^^^^ Rails/MailerName: Mailer should end with `Mailer` suffix.
end

User = Class.new(ActionMailer::Base)
^^^^ Rails/MailerName: Mailer should end with `Mailer` suffix.

Admin::User = Class.new(ActionMailer::Base)
       ^^^^ Rails/MailerName: Mailer should end with `Mailer` suffix.

Thing = Class.new(ApplicationMailer)
^^^^^ Rails/MailerName: Mailer should end with `Mailer` suffix.

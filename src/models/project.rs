use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Monitor, User};

#[model]
pub struct Project {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub monitors: HasMany<Monitor>,
}

/// Projects are private to their owner. Strangers get a `404`, so ids can't be probed.
pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub fn view(user: &User, project: &Project) -> Access {
        Self::owner_only(user, project)
    }

    pub fn update(user: &User, project: &Project) -> Access {
        Self::owner_only(user, project)
    }

    pub fn delete(user: &User, project: &Project) -> Access {
        Self::owner_only(user, project)
    }
}

impl ProjectPolicy {
    fn owner_only(user: &User, project: &Project) -> Access {
        if user.id == project.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            user: User::factory(),
            name: fake.company(),
        })
    }
}

mod common;

use featherboard::billing::{BillingStatus, get_billing_view};
use featherboard::models::SubscriptionStatus;
use featherboard::plan::Plan;

use crate::common::test_db;

#[tokio::test]
async fn billing_view_covers_unconfigured_free_and_active_states() {
    let db = test_db().await;

    let view = get_billing_view(&db, 1, false).await.unwrap();
    assert_eq!(view.plan, Plan::Free);
    assert_eq!(view.status, BillingStatus::NotConfigured);
    assert!(view.subscription.is_none());
    assert!(view.idempotency_key.is_none());
    assert!(!view.can_upgrade);

    let view = get_billing_view(&db, 1, true).await.unwrap();
    assert_eq!(view.plan, Plan::Free);
    assert_eq!(view.status, BillingStatus::Free);
    assert!(view.subscription.is_none());
    assert!(view.idempotency_key.is_some());
    assert!(view.can_upgrade);

    sqlx::query(
        "INSERT INTO subscriptions
         (org_id, stripe_customer_id, stripe_subscription_id, status, stripe_event_created_at)
         VALUES (1, 'cus_123', 'sub_123', ?, 1)",
    )
    .bind(SubscriptionStatus::Active.as_str())
    .execute(&db)
    .await
    .unwrap();

    let view = get_billing_view(&db, 1, true).await.unwrap();
    assert_eq!(view.plan, Plan::Pro);
    assert_eq!(view.status, BillingStatus::Active);
    assert!(view.subscription.is_some());
    assert!(view.idempotency_key.is_none());
    assert!(!view.can_upgrade);
}

#[tokio::test]
async fn canceled_and_incomplete_subscriptions_return_to_free_plan() {
    let db = test_db().await;

    for (org_id, status) in [
        (1, SubscriptionStatus::Canceled),
        (2, SubscriptionStatus::Incomplete),
        (3, SubscriptionStatus::IncompleteExpired),
    ] {
        if org_id != 1 {
            sqlx::query("INSERT INTO organizations (id, name, slug) VALUES (?, ?, ?)")
                .bind(org_id)
                .bind(format!("Org {org_id}"))
                .bind(format!("org-{org_id}"))
                .execute(&db)
                .await
                .unwrap();
        }
        sqlx::query(
            "INSERT INTO subscriptions
             (org_id, stripe_customer_id, stripe_subscription_id, status, stripe_event_created_at)
             VALUES (?, ?, ?, ?, 1)",
        )
        .bind(org_id)
        .bind(format!("cus_{org_id}"))
        .bind(format!("sub_{org_id}"))
        .bind(status.as_str())
        .execute(&db)
        .await
        .unwrap();

        let view = get_billing_view(&db, org_id, true).await.unwrap();
        assert_eq!(view.plan, Plan::Free);
        assert_eq!(view.status, BillingStatus::Free);
        assert!(view.subscription.is_none());
        assert!(view.idempotency_key.is_some());
        assert!(view.can_upgrade);
    }
}

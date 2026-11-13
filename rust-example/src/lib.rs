//! # Rust SDK Example
//!
//! This file only contains test code; see `main.rs` for example code.

#[cfg(test)]
mod test {
    use std::{
        collections::{BTreeSet, HashMap},
        path::PathBuf,
        sync::Arc,
    };

    use lexe::{
        bip39::Mnemonic,
        bitcoin::{
            address::{Address, NetworkUnchecked},
            Transaction,
        },
        config::{
            DeployEnv, Network, WalletEnv, WalletEnvConfig, WalletEnvDbConfig,
            WalletUserConfig, WalletUserDbConfig,
        },
        rust_decimal::Decimal,
        semver,
        types::{
            auth::{
                ClientCredentials, Credentials, CredentialsRef, Measurement,
                NodePk, RootSeed, Scope, UserPk,
            },
            bitcoin::{
                Amount, ChannelId, ClaimMethod, ConfirmationPriority,
                DescriptionHash, Invoice, LnurlPayRequest,
                LnurlPayRequestMetadata, LnurlWithdrawRequest, Offer, OutPoint,
                PayerProof, PaymentMethod, PaymentUriMethod, Txid,
                UserChannelId,
            },
            command::{
                AnalyzeRequest, AnalyzeResponse, AutoWithdrawDestination,
                BitcoinOrFiat, Budget, BudgetInfo, BudgetReset,
                BudgetResetInfo, BudgetResetInterval, CancelPaymentRequest,
                CashAppBuyRequest, CashAppBuyResponse, ChannelDetails,
                CheckAddressResponse, ClaimableDetails, ClientInfo,
                ClientInfoResponse, CloseChannelRequest, CreateClientRequest,
                CreateClientResponse, CreateInvoiceRequest,
                CreateInvoiceResponse, CreateOfferRequest, CreateOfferResponse,
                CreatePayerProofRequest, CreatePayerProofResponse,
                CredentialKind, GetClientInfoResponse,
                GetExclusiveAddressResponse, GetHumanBitcoinAddressResponse,
                GetNextUnusedAddressResponse, GetPaymentByIdRequest,
                GetPaymentRequest, GetPaymentResponse,
                GetUpdatedPaymentsRequest, GetUpdatedPaymentsResponse,
                ListChannelsResponse, ListClientsResponse,
                ListPaymentsResponse, NodeInfo, OpenChannelRequest,
                OpenChannelResponse, PayInvoiceRequest, PayLnurlRequest,
                PayOfferRequest, PayOnchainPreflightRequest,
                PayOnchainPreflightResponse, PayOnchainRequest, PayRequest,
                PayableDetails, PayerProofDisclosures, PaymentSyncSummary,
                RevokeClientRequest, UpdateClientRequest,
                UpdatePersonalNoteRequest, UpdateUserSettingsRequest,
                UserSettings, WaitForNextPaymentRequest,
                WaitForNextPaymentResponse, WaitForPaymentUpdateRequest,
                WithdrawLnurlRequest,
            },
            payment::{
                ClientPaymentId, LnClaimId, OfferId, OpaqueMetadata, Order,
                Payment, PaymentCreatedIndex, PaymentDirection, PaymentFilter,
                PaymentHash, PaymentId, PaymentKind, PaymentPreimage,
                PaymentRail, PaymentSecret, PaymentStatus, PaymentUpdatedIndex,
            },
            util::{Ppm, TimestampMs},
        },
        util::{ed25519, ByteArray, NostrPk},
        wallet::LexeWallet,
    };

    /// Test that the SDK reexports all types required to call all functions
    /// and handle all results of all stable APIs, by writing fake code which
    /// references all of those types; in other words, all types can be named.
    ///
    /// - Structs are constructed and destructured exhaustively, so adding a
    ///   field fails compilation here until the example covers it.
    /// - Values are built with real constructors on dummy inputs to prove that
    ///   each type is also *instantiable* via the SDK.
    ///
    /// This test is `#[ignore]`d because it can't actually run - it just needs
    /// to compile to verify all types are properly exported.
    #[ignore]
    #[test]
    fn test_stable_apis_nameable() {
        #![allow(dead_code, unused_variables)]

        // --- Config types ---
        let wallet_env: WalletEnv = WalletEnv::mainnet();
        let _: WalletEnv = WalletEnv::testnet3();
        let _: WalletEnv = WalletEnv::regtest(false);
        let _: DeployEnv = wallet_env.deploy_env;
        let _: Network = wallet_env.network;
        let _: bool = wallet_env.use_sgx;
        let _env_config: WalletEnvConfig = WalletEnvConfig::mainnet();
        let _env_config: WalletEnvConfig = WalletEnvConfig::testnet3();

        // --- Credential types ---
        let root_seed: &RootSeed = &RootSeed::from_bytes(&[69; 32]).unwrap();
        let client_creds: ClientCredentials =
            ClientCredentials::from_string("eyJ...").unwrap();
        let credentials: Credentials =
            Credentials::RootSeed(RootSeed::from_bytes(&[69; 32]).unwrap());
        let credentials: Credentials =
            Credentials::ClientCredentials(client_creds);
        let credentials_ref: CredentialsRef<'_> = credentials.as_ref();

        // --- Seed file I/O ---
        let data_dir: PathBuf = lexe::default_lexe_data_dir().unwrap();
        let env_config: WalletEnvConfig = WalletEnvConfig::mainnet();
        // Seedphrase path
        let _seedphrase_path: PathBuf = env_config.seedphrase_path(&data_dir);
        let _seedphrase_path: PathBuf =
            env_config.wallet_env.seedphrase_path(&data_dir);
        // RootSeed convenience I/O (resolves default ~/.lexe path)
        let _root_seed: Option<RootSeed> =
            RootSeed::read(&env_config.wallet_env).unwrap();
        let _: () = root_seed.write(&env_config.wallet_env).unwrap();
        // RootSeed path-based I/O
        let _root_seed: Option<RootSeed> =
            RootSeed::read_from_path(&_seedphrase_path).unwrap();
        let _: () = root_seed.write_to_path(&_seedphrase_path).unwrap();
        let mnemonic: Mnemonic = root_seed.to_mnemonic();
        let _root_seed: RootSeed = RootSeed::from_mnemonic(mnemonic).unwrap();
        let _: &[u8] = root_seed.as_bytes();
        let _: String = root_seed.to_hex();
        let _root_seed: RootSeed =
            RootSeed::from_bytes(root_seed.as_bytes()).unwrap();
        let _root_seed: RootSeed =
            RootSeed::from_hex(&root_seed.to_hex()).unwrap();
        let user_pk: UserPk = root_seed.derive_user_pk();
        let _: [u8; 32] = user_pk.to_array();
        let _: &[u8] = user_pk.as_slice();
        let _: String = user_pk.to_hex();
        let node_pk: NodePk = root_seed.derive_node_pk();
        let _: String = node_pk.to_hex();

        // --- Crypto types ---
        let pubkey: ed25519::PublicKey = ed25519::PublicKey::new([69; 32]);
        let _: String = pubkey.to_string();
        let encrypted: Vec<u8> =
            root_seed.password_encrypt("password").unwrap();
        let _root_seed: RootSeed =
            RootSeed::password_decrypt("password", encrypted).unwrap();

        // --- DB config types ---
        let env_db_config: WalletEnvDbConfig =
            WalletEnvDbConfig::new(wallet_env, data_dir.clone());
        let _: &PathBuf = env_db_config.lexe_data_dir();
        let _: &PathBuf = env_db_config.env_db_dir();
        let user_db_config: WalletUserDbConfig =
            WalletUserDbConfig::new(env_db_config.clone(), user_pk);
        let _user_db_config: WalletUserDbConfig =
            WalletUserDbConfig::from_credentials(
                credentials_ref,
                env_db_config,
            )
            .unwrap();
        let _: &WalletEnvDbConfig = user_db_config.env_db_config();
        let _: UserPk = user_db_config.user_pk();
        let _: &PathBuf = user_db_config.lexe_data_dir();
        let _: &PathBuf = user_db_config.env_db_dir();
        let _: &PathBuf = user_db_config.user_db_dir();

        // --- LexeWallet constructors ---
        let wallet: LexeWallet = LexeWallet::fresh(
            env_config.clone(),
            credentials_ref,
            Some(data_dir.clone()),
        )
        .unwrap();
        let _wallet: Option<LexeWallet> = LexeWallet::load(
            env_config.clone(),
            credentials_ref,
            Some(data_dir.clone()),
        )
        .unwrap();
        let wallet: LexeWallet = LexeWallet::load_or_fresh(
            env_config.clone(),
            credentials_ref,
            Some(data_dir),
        )
        .unwrap();

        let _wallet_without_db: LexeWallet =
            LexeWallet::without_db(env_config.clone(), credentials_ref)
                .unwrap();

        // --- LexeWallet DB methods ---

        async fn test_wallet_db_async(wallet: &LexeWallet) {
            // sync_payments
            let PaymentSyncSummary {
                latest_updated_index,
                num_new,
                num_updated,
            } = wallet.sync_payments().await.unwrap();
            let _: Option<PaymentUpdatedIndex> = latest_updated_index;
            let _: usize = num_new;
            let _: usize = num_updated;

            // list_payments
            let ListPaymentsResponse {
                payments,
                next_index,
            } = wallet
                .list_payments(&PaymentFilter::All, None, None, None)
                .unwrap();
            let _: Vec<Payment> = payments;
            let _: Option<PaymentCreatedIndex> = next_index;

            // Test all filter variants
            let _ = wallet.list_payments(
                &PaymentFilter::Pending,
                Some(Order::Asc),
                Some(10),
                None,
            );
            let _ = wallet.list_payments(
                &PaymentFilter::Completed,
                None,
                None,
                None,
            );
            let _ =
                wallet.list_payments(&PaymentFilter::Failed, None, None, None);
            let _ = wallet.list_payments(
                &PaymentFilter::Finalized,
                None,
                None,
                None,
            );

            wallet.clear_payments().unwrap();

            // wait_for_payment
            let index: PaymentCreatedIndex =
                "1687090000000-ln_6973...".parse().unwrap();
            let _: Payment =
                wallet.wait_for_payment(index, None).await.unwrap();
        }

        // --- LexeWallet shared methods ---
        let user_config: &WalletUserConfig = wallet.user_config();
        let _: UserPk = user_config.user_pk;
        let _: WalletEnvConfig = user_config.env_config.clone();

        async fn test_wallet_async(wallet: &LexeWallet) {
            // node_info
            let NodeInfo {
                version,
                measurement,
                user_pk,
                node_pk,
                balance,
                lightning_balance,
                lightning_sendable_balance,
                lightning_max_sendable_balance,
                onchain_balance,
                onchain_trusted_balance,
                num_channels,
                num_usable_channels,
            } = wallet.node_info().await.unwrap();
            let _: semver::Version = version;
            let _: Measurement = measurement;
            let _: String = measurement.to_hex();
            let _: UserPk = user_pk;
            let _: NodePk = node_pk;
            let _: Amount = balance;
            let _: Amount = lightning_balance;
            let _: Amount = lightning_sendable_balance;
            let _: Amount = lightning_max_sendable_balance;
            let _: Amount = onchain_balance;
            let _: Amount = onchain_trusted_balance;
            let _: usize = num_channels;
            let _: usize = num_usable_channels;

            // list_channels
            let ListChannelsResponse { channels } =
                wallet.list_channels().await.unwrap();
            let ChannelDetails {
                channel_id,
                user_channel_id,
                funding_txo,
                is_usable,
                channel_value,
                our_balance,
                their_balance,
                punishment_reserve,
                outbound_capacity,
                inbound_capacity,
            } = channels.into_iter().next().unwrap();
            let _: ChannelId = channel_id;
            let _: UserChannelId = user_channel_id;
            let _: Option<OutPoint> = funding_txo;
            let _: bool = is_usable;
            let _: Amount = channel_value;
            let _: Amount = our_balance;
            let _: Amount = their_balance;
            let _: Amount = punishment_reserve;
            let _: Amount = outbound_capacity;
            let _: Amount = inbound_capacity;

            // open_channel
            let req = OpenChannelRequest {
                value: Amount::from_sats_u32(1_000_000),
                user_channel_id: None,
            };
            let OpenChannelResponse {
                channel_id,
                user_channel_id,
            } = wallet.open_channel(req).await.unwrap();
            let _: ChannelId = channel_id;
            let _: UserChannelId = user_channel_id;

            // close_channel
            let req = CloseChannelRequest { channel_id };
            wallet.close_channel(req).await.unwrap();

            // analyze
            let req = AnalyzeRequest {
                payment_string: "lnondeezn".to_owned(),
            };
            let AnalyzeResponse {
                payables,
                claimables,
            } = wallet.analyze(req).await.unwrap();

            // payables
            let PayableDetails {
                payable,
                method,
                description,
                amount,
                min_amount,
                max_amount,
                expires_at,
            } = payables.into_iter().next().unwrap();
            let _: String = payable;
            let _: Option<String> = description;
            let _: Option<Amount> = amount;
            let _: Option<Amount> = min_amount;
            let _: Option<Amount> = max_amount;
            let _: Option<TimestampMs> = expires_at;
            let _: &'static str = method.kind();
            match method {
                PaymentMethod::Onchain {
                    address,
                    amount,
                    label,
                    message,
                } => {
                    let _: Address = address;
                    let _: Option<Amount> = amount;
                    let _: Option<String> = label;
                    let _: Option<String> = message;
                }
                PaymentMethod::Invoice {
                    invoice,
                    lud12_comment,
                } => {
                    let _: Invoice = invoice;
                    let _: Option<String> = lud12_comment;
                }
                PaymentMethod::Offer {
                    offer,
                    bip321_amount,
                    human_bitcoin_address,
                } => {
                    let _: Offer = offer;
                    let _: Option<Amount> = bip321_amount;
                    let _: Option<String> = human_bitcoin_address;
                }
                PaymentMethod::LnurlPay {
                    pay_request,
                    lnurl,
                    lightning_address,
                } => {
                    let _: LnurlPayRequest = pay_request;
                    let _: LnurlPayRequestMetadata = pay_request.metadata;
                    let _: String = lnurl;
                    let _: Option<String> = lightning_address;
                }
            };
            // claimables
            let ClaimableDetails {
                claimable,
                method,
                description,
                min_amount,
                max_amount,
            } = claimables.into_iter().next().unwrap();
            let _: String = claimable;
            let _: Option<String> = description;
            let _: Option<Amount> = min_amount;
            let _: Option<Amount> = max_amount;
            match method {
                ClaimMethod::LnurlWithdraw {
                    lnurl,
                    withdraw_request,
                } => {
                    let _: String = lnurl;
                    let _: LnurlWithdrawRequest = withdraw_request;
                }
            }

            // pay
            let req = PayRequest {
                payable: "lnondeenz".to_string(),
                amount: None,
                message: None,
                personal_note: None,
                metadata: None,
                fee_limit: None,
            };
            let _: Payment = wallet.pay(req).await.unwrap();

            // create_invoice
            let req = CreateInvoiceRequest {
                expiration_secs: Some(3600),
                amount: None,
                description: None,
                description_hash: None,
                personal_note: None,
                partner_pk: None,
                partner_prop_fee: None,
                partner_base_fee: None,
                metadata: None,
            };
            let CreateInvoiceResponse {
                index,
                invoice,
                description,
                description_hash,
                amount,
                created_at,
                expires_at,
                payment_hash,
                payment_secret,
            } = wallet.create_invoice(req).await.unwrap();
            let _: PaymentCreatedIndex = index;
            let _: Invoice = invoice;
            let _: Option<String> = description;
            let _: Option<DescriptionHash> = description_hash;
            let _: Option<Amount> = amount;
            let _: TimestampMs = created_at;
            let _: TimestampMs = expires_at;
            let _: PaymentHash = payment_hash;
            let _: PaymentSecret = payment_secret;

            // pay_invoice
            let invoice: Invoice = "lnbc1...".parse().unwrap();
            let partner_pk: UserPk = UserPk::from_array([69; 32]);
            let req = PayInvoiceRequest {
                invoice,
                fallback_amount: None,
                lud12_comment: None,
                personal_note: Some("Test payment".to_string()),
                partner_pk: Some(partner_pk),
                partner_prop_fee: Some(Ppm::try_from(10_000).unwrap()),
                partner_base_fee: Some(Amount::from_sats_u32(10)),
                metadata: Some(r#"{"order_id":"abc123"}"#.parse().unwrap()),
                fee_limit: None,
            };
            let _: Payment = wallet.pay_invoice(req).await.unwrap();

            // create_offer
            let req = CreateOfferRequest {
                description: Some("Donations".to_string()),
                min_amount: None,
                expiration_secs: None,
            };
            let CreateOfferResponse { offer } =
                wallet.create_offer(req).await.unwrap();
            let _: Offer = offer;

            // pay_offer
            let offer: Offer = "lno1...".parse().unwrap();
            let client_payment_id = ClientPaymentId::generate();
            let req = PayOfferRequest {
                offer,
                amount: Amount::from_sats_u32(1000),
                client_payment_id: Some(client_payment_id),
                message: None,
                personal_note: None,
                metadata: None,
                fee_limit: None,
            };
            let _: Payment = wallet.pay_offer(req).await.unwrap();

            // get_next_unused_address
            let GetNextUnusedAddressResponse { address } =
                wallet.get_next_unused_address().await.unwrap();
            let _: Address<NetworkUnchecked> = address;

            // get_exclusive_address
            let GetExclusiveAddressResponse { address } =
                wallet.get_exclusive_address().await.unwrap();
            let _: Address<NetworkUnchecked> = address;

            // check_address
            let CheckAddressResponse {
                payments,
                synced_block_height,
            } = wallet.check_address(address).await.unwrap();
            let _: Vec<Payment> = payments;
            let _: u32 = synced_block_height;

            // pay_onchain
            let address: Address<NetworkUnchecked> = "bc1...".parse().unwrap();
            let client_payment_id = ClientPaymentId::generate();
            let req = PayOnchainRequest {
                address,
                amount: Amount::from_sats_u32(10_000),
                priority: Some(ConfirmationPriority::Normal),
                client_payment_id: Some(client_payment_id),
                personal_note: None,
                metadata: None,
                fee_limit: None,
            };
            let _: Payment = wallet.pay_onchain(req).await.unwrap();

            // pay_onchain_preflight
            let address: Address<NetworkUnchecked> = "bc1...".parse().unwrap();
            let req = PayOnchainPreflightRequest {
                address,
                amount: Amount::from_sats_u32(10_000),
                client_payment_id: None,
                fee_limit: None,
            };
            let PayOnchainPreflightResponse {
                high_fees,
                normal_fees,
                background_fees,
            } = wallet.pay_onchain_preflight(req).await.unwrap();
            let _: Option<Amount> = high_fees;
            let _: Amount = normal_fees;
            let _: Amount = background_fees;

            // pay_lnurl
            let partner_pk: UserPk = UserPk::from_array([69; 32]);
            let req = PayLnurlRequest {
                lnurl: Some("lnurl1...".to_string()),
                pay_request: None,
                amount: Amount::from_sats_u32(1000),
                message: None,
                personal_note: None,
                partner_pk: Some(partner_pk),
                partner_prop_fee: Some(Ppm::try_from(10_000).unwrap()),
                partner_base_fee: Some(Amount::from_sats_u32(10)),
                metadata: None,
                fee_limit: None,
            };
            let _: Payment = wallet.pay_lnurl(req).await.unwrap();

            // withdraw_lnurl
            let req = WithdrawLnurlRequest {
                lnurl: Some("lnurl1...".to_string()),
                withdraw_request: None,
                amount: Some(Amount::from_sats_u32(1000)),
                description: None,
                personal_note: None,
                metadata: None,
            };
            let _: Payment = wallet.withdraw_lnurl(req).await.unwrap();

            // buy_with_cash_app
            let req = CashAppBuyRequest {
                amount: Amount::from_sats_u32(5000),
            };
            let CashAppBuyResponse {
                redirect_url,
                index,
            } = wallet.buy_with_cash_app(req).await.unwrap();
            let _: String = redirect_url;
            let _: PaymentCreatedIndex = index;

            // get_human_bitcoin_address
            let GetHumanBitcoinAddressResponse {
                human_bitcoin_address,
                lightning_address,
                offer,
                updatable,
            } = wallet.get_human_bitcoin_address().await.unwrap();
            let _: String = human_bitcoin_address;
            let _: String = lightning_address;
            let _: Offer = offer;
            let _: bool = updatable;

            // update_human_bitcoin_address
            let _: GetHumanBitcoinAddressResponse = wallet
                .update_human_bitcoin_address("username")
                .await
                .unwrap();

            // create_payer_proof
            let req: CreatePayerProofRequest = CreatePayerProofRequest {
                index: "1687090000000-ln_6973...".parse().unwrap(),
                disclosures: PayerProofDisclosures {
                    offer_description: true,
                    offer_issuer: true,
                    invreq_payer_note: true,
                    invoice_amount: true,
                    invoice_created_at: true,
                    additional_disclosures: BTreeSet::new(),
                },
                proof_note: Some("3f9a2c8e1b7d40561a0e".to_owned()),
            };
            let CreatePayerProofResponse { proof } =
                wallet.create_payer_proof(req).await.unwrap();
            let _: PayerProof = proof;

            // get_payment
            let req: GetPaymentRequest = GetPaymentRequest {
                index: "1687090000000-ln_6973...".parse().unwrap(),
            };
            let GetPaymentResponse { payment } =
                wallet.get_payment(req).await.unwrap();
            let Payment {
                index,
                rail,
                kind,
                direction,
                hash,
                preimage,
                offer_id,
                txid,
                amount,
                fees,
                partner_pk,
                partner_prop_fee,
                partner_base_fee,
                status,
                status_msg,
                address,
                invoice,
                tx,
                client_pk,
                nwc_client_pk,
                payer_name,
                message,
                personal_note,
                metadata,
                priority,
                expires_at,
                finalized_at,
                created_at,
                updated_at,
            } = payment.unwrap();
            let _: PaymentCreatedIndex = index;
            let _: PaymentId = index.id;
            // PaymentId variant payload types
            let _: ClientPaymentId = ClientPaymentId::from_array([69; 32]);
            let _: LnClaimId = LnClaimId::from_array([69; 32]);
            let _: PaymentRail = rail;
            let _: PaymentKind = kind;
            let _: PaymentDirection = direction;
            let _: Option<PaymentHash> = hash;
            let _: Option<PaymentPreimage> = preimage;
            let _: Option<OfferId> = offer_id;
            let _: Option<Txid> = txid;
            let _: Option<Amount> = amount;
            let _: Amount = fees;
            let _: Option<UserPk> = partner_pk;
            let _: Option<Ppm> = partner_prop_fee;
            let _: Option<Amount> = partner_base_fee;
            let _: PaymentStatus = status;
            let _: Option<OpaqueMetadata> = metadata;
            let _: String = status_msg;
            let _: Option<Arc<Address<NetworkUnchecked>>> = address;
            let _: Option<Arc<Invoice>> = invoice;
            let _: Option<Arc<Transaction>> = tx;
            let _: Option<ed25519::PublicKey> = client_pk;
            let _: Option<NostrPk> = nwc_client_pk;
            let _: Option<String> = payer_name;
            let _: Option<String> = message;
            let _: Option<String> = personal_note;
            let _: Option<ConfirmationPriority> = priority;
            let _: Option<TimestampMs> = expires_at;
            let _: Option<TimestampMs> = finalized_at;
            let _: TimestampMs = created_at;
            let _: TimestampMs = updated_at;

            // get_payment_by_id
            let invoice: Invoice = "lnbc1...".parse().unwrap();
            let req: GetPaymentByIdRequest = GetPaymentByIdRequest {
                id: invoice.payment_id(),
            };
            let GetPaymentResponse { payment } =
                wallet.get_payment_by_id(req).await.unwrap();
            let _: Option<Payment> = payment;

            // get_updated_payments
            let req: GetUpdatedPaymentsRequest = GetUpdatedPaymentsRequest {
                start_index: None,
                limit: None,
            };
            let GetUpdatedPaymentsResponse {
                payments,
                updated_index,
            } = wallet.get_updated_payments(req).await.unwrap();
            let _: Vec<Payment> = payments;
            let _: Option<PaymentUpdatedIndex> = updated_index;

            // wait_for_next_payment
            let req: WaitForNextPaymentRequest = WaitForNextPaymentRequest {
                start_index: None,
                timeout: None,
            };
            let WaitForNextPaymentResponse {
                payment,
                next_start_index,
            } = wallet.wait_for_next_payment(req).await.unwrap();
            let _: Payment = payment;
            let _: PaymentUpdatedIndex = next_start_index;

            // wait_for_payment_by_id
            let invoice: Invoice = "lnbc1...".parse().unwrap();
            let _: Payment = wallet
                .wait_for_payment_by_id(invoice.payment_id(), None)
                .await
                .unwrap();

            // wait_for_payment_update
            let req: WaitForPaymentUpdateRequest =
                WaitForPaymentUpdateRequest {
                    id: invoice.payment_id(),
                    after: None,
                    timeout: None,
                };
            let payment: Payment =
                wallet.wait_for_payment_update(req).await.unwrap();
            let _: PaymentUpdatedIndex = payment.updated_index();

            // update_personal_note
            let req = UpdatePersonalNoteRequest {
                index: "1687090000000-ln_6973...".parse().unwrap(),
                personal_note: Some("A note".to_string()),
            };
            wallet.update_personal_note(req).await.unwrap();

            // client_info
            let GetClientInfoResponse {
                kind,
                user_pk,
                client_pk,
                created_at,
                expires_at,
                label,
                scopes,
                permissions,
                effective_permissions,
                budget,
            } = wallet.client_info().await.unwrap();
            let _: CredentialKind = kind;
            let _: Option<UserPk> = user_pk;
            let _: Option<ed25519::PublicKey> = client_pk;
            let _: Option<TimestampMs> = created_at;
            let _: Option<TimestampMs> = expires_at;
            let _: Option<String> = label;
            let _: Vec<String> = scopes;
            let _: Vec<String> = permissions;
            let _: Vec<String> = effective_permissions;
            let _: Option<BudgetInfo> = budget;
            let _ = matches!(kind, CredentialKind::RootSeed);

            // cancel_payment
            let req = CancelPaymentRequest {
                index: "1687090000000-ln_6973...".parse().unwrap(),
            };
            wallet.cancel_payment(req).await.unwrap();

            // list_clients
            let ListClientsResponse { clients } =
                wallet.list_clients().await.unwrap();
            let clients: HashMap<ed25519::PublicKey, ClientInfo> = clients;
            let ClientInfo {
                client_pk,
                created_at,
                expires_at,
                label,
                scopes,
                permissions,
                effective_permissions,
                budget,
            } = clients.into_values().next().unwrap();
            let _: ed25519::PublicKey = client_pk;
            let _: TimestampMs = created_at;
            let _: Option<TimestampMs> = expires_at;
            let _: Option<String> = label;
            let _: Vec<String> = scopes;
            let _: Vec<String> = permissions;
            let _: Vec<String> = effective_permissions;
            let _: Option<BudgetInfo> = budget;

            // Budget types
            let limit: BitcoinOrFiat =
                BitcoinOrFiat::Bitcoin(Amount::from_sats_u32(100_000));
            let _: BitcoinOrFiat = BitcoinOrFiat::Fiat {
                amount: Decimal::from(20),
                currency: "USD".to_owned(),
            };
            let reset: BudgetReset = BudgetReset {
                interval: BudgetResetInterval::Monthly,
                interval_count: Some(1),
                utc_offset_mins: None,
            };
            let budget: Budget = Budget {
                limit,
                reset: Some(reset),
            };

            // create_client
            let req = CreateClientRequest {
                expires_at: None,
                label: Some("my-client".to_string()),
                scopes: BTreeSet::from([Scope::Full]),
                permissions: Vec::new(),
                budget: Some(budget),
            };
            let CreateClientResponse {
                client_pk,
                client_credentials,
                created_at,
                effective_permissions,
                budget,
            } = wallet.create_client(req).await.unwrap();
            let _: ed25519::PublicKey = client_pk;
            let _: ClientCredentials = client_credentials;
            let _: TimestampMs = created_at;
            let _: Vec<String> = effective_permissions;
            let BudgetInfo {
                limit,
                reset,
                spendable,
            } = budget.unwrap();
            let _: BitcoinOrFiat = limit;
            let _: BitcoinOrFiat = spendable;
            let BudgetResetInfo {
                interval,
                interval_count,
                utc_offset_mins,
                next_reset,
            } = reset.unwrap();
            let _: BudgetResetInterval = interval;
            let _: u8 = interval_count;
            let _: i32 = utc_offset_mins;
            let _: TimestampMs = next_reset;

            // update_client
            let req = UpdateClientRequest {
                client_pk,
                new_label: Some(Some("renamed-client".to_string())),
                new_expires_at: Some(None),
                new_permissions: None,
                new_scopes: None,
                new_budget_limit: Some(Some(limit)),
                new_budget_reset: Some(None),
            };
            let ClientInfoResponse { client } =
                wallet.update_client(req).await.unwrap();
            let _: ClientInfo = client;

            // revoke_client
            let req = RevokeClientRequest { client_pk };
            let ClientInfoResponse { client } =
                wallet.revoke_client(req).await.unwrap();
            let _: ClientInfo = client;

            // get_user_settings
            let UserSettings {
                auto_withdraw_destination,
                auto_withdraw_paused,
                auto_withdraw_threshold,
                preferred_fiat_currency,
            } = wallet.get_user_settings().await.unwrap();
            let _: Option<AutoWithdrawDestination> = auto_withdraw_destination;
            let _: bool = auto_withdraw_paused;
            let _: Option<Amount> = auto_withdraw_threshold;
            let _: Option<String> = preferred_fiat_currency;

            // update_user_settings
            let address: Address<NetworkUnchecked> = "bc1...".parse().unwrap();
            let threshold = Amount::from_sats_u32(100_000);
            let req = UpdateUserSettingsRequest {
                new_auto_withdraw_destination: Some(Some(
                    AutoWithdrawDestination::Address { address },
                )),
                new_auto_withdraw_paused: Some(false),
                new_auto_withdraw_threshold: Some(Some(threshold)),
                new_preferred_fiat_currency: Some("USD".to_owned()),
            };
            let _: UserSettings =
                wallet.update_user_settings(req).await.unwrap();
        }

        async fn test_signup(wallet: &LexeWallet, root_seed: &RootSeed) {
            let partner_pk: Option<UserPk> = None;
            wallet.signup(root_seed, partner_pk).await.unwrap();
        }

        async fn test_provision(wallet: &LexeWallet) {
            let credentials: Credentials = Credentials::ClientCredentials(
                ClientCredentials::from_string("eyJ...").unwrap(),
            );
            let credentials_ref: CredentialsRef<'_> = credentials.as_ref();
            wallet.provision(credentials_ref).await.unwrap();
        }
    }
}

# TokenEstate Technical Documentation

## Architecture Overview

TokenEstate is a production-grade fractional real estate investment platform built on Andromeda aOS. The platform enables the tokenization of real estate properties, allowing multiple investors to own fractions of high-value properties through blockchain-based tokens.

### Core Components

#### 1. Smart Contracts (Andromeda ADO)
- **Property Token Contract**: Core tokenization logic for individual properties
- **Marketplace Contract**: Secondary market trading functionality
- **Governance Contract**: DAO-based decision making for platform parameters
- **Yield Distributor**: Automated yield distribution to token holders

#### 2. Frontend Application (React + TypeScript)
- **Investment Interface**: Property browsing and token purchasing
- **Portfolio Dashboard**: Holdings tracking and yield monitoring
- **Property Management**: Tools for property managers
- **Analytics Dashboard**: Performance metrics and insights

#### 3. Backend API (Node.js + TypeScript)
- **REST API**: Data management and off-chain operations
- **User Management**: Authentication and profile management
- **Property Data**: Property information and metadata
- **Analytics Engine**: Performance calculations and reporting

#### 4. Infrastructure
- **Database**: PostgreSQL for off-chain data
- **Cache**: Redis for performance optimization
- **File Storage**: IPFS for property documents and images
- **Monitoring**: Comprehensive logging and metrics

## Smart Contract Architecture

### Property Token Contract

The Property Token Contract is the core component that handles the tokenization of individual real estate properties.

#### Key Features

1. **Property Tokenization**
   - Converts real estate properties into tradeable tokens
   - Each property has its own contract instance for isolation
   - Configurable token supply and pricing

2. **Fractional Ownership**
   - Enables multiple investors to own portions of properties
   - Ownership tracking with precision to individual tokens
   - Automated ownership percentage calculations

3. **Investment Management**
   - Minimum investment thresholds to prevent spam
   - Maximum ownership limits to prevent concentration
   - Slippage protection for price-sensitive purchases

4. **Yield Distribution**
   - Proportional distribution of rental income
   - Support for multiple yield types (rental, bonus, capital)
   - Automatic calculation and distribution to all holders

5. **Secondary Market**
   - Token transfer functionality for trading
   - Maintains investment cost basis for tax purposes
   - Real-time ownership updates

#### Contract State

```rust
pub struct PropertyInfo {
    pub property_id: String,          // Unique identifier
    pub name: String,                 // Human-readable name
    pub address: String,              // Physical address
    pub total_value: Uint128,         // Property valuation (micro-USD)
    pub total_tokens: Uint128,        // Total token supply
    pub available_tokens: Uint128,    // Tokens available for purchase
    pub manager: Addr,                // Property manager address
    pub expected_yield: Decimal,      // Expected annual yield %
    pub status: PropertyStatus,       // Current property status
    pub metadata_uri: Option<String>, // IPFS metadata hash
    pub created_at: u64,              // Creation timestamp
    pub updated_at: u64,              // Last update timestamp
}

pub struct TokenHolder {
    pub holder: Addr,                 // Holder address
    pub token_count: Uint128,         // Number of tokens owned
    pub invested_amount: Uint128,     // Total amount invested
    pub first_acquired: u64,          // First purchase timestamp
    pub last_acquired: u64,           // Most recent purchase
    pub total_yield_received: Uint128, // Total yield received
}

pub struct Config {
    pub admin: Addr,                  // Contract administrator
    pub min_investment: Uint128,      // Minimum investment amount
    pub max_ownership_percentage: Decimal, // Max ownership limit
    pub platform_fee: Decimal,       // Platform fee percentage
    pub registration_open: bool,      // Registration status
    pub fee_recipient: Addr,          // Fee collection address
}
```

#### Key Operations

1. **Token Purchase**
   ```rust
   PurchaseTokens {
       token_count: Uint128,    // Number of tokens to buy
       max_amount: Uint128,     // Maximum willing to pay
   }
   ```

2. **Token Transfer**
   ```rust
   TransferTokens {
       to: Addr,               // Recipient address
       token_count: Uint128,   // Number of tokens to transfer
   }
   ```

3. **Yield Distribution**
   ```rust
   DistributeYield {
       total_amount: Uint128,  // Total yield to distribute
       period: String,         // Distribution period
       yield_type: YieldType,  // Type of yield
       notes: Option<String>,  // Optional notes
   }
   ```

### Error Handling

The contract implements comprehensive error handling with descriptive error messages:

```rust
pub enum ContractError {
    Unauthorized { action: String, required_role: String },
    PropertyNotFound { property_id: String },
    InsufficientTokens { requested: u128, available: u128 },
    ExceedsOwnershipLimit { resulting_percentage: String, max_percentage: String },
    ContractPaused,
    // ... additional error types
}
```

## Frontend Architecture

### Technology Stack

- **React 18**: Modern React with hooks and concurrent features
- **TypeScript**: Full type safety across the application
- **Material-UI**: Professional UI components and theming
- **Redux Toolkit**: Predictable state management
- **React Router**: Client-side routing
- **CosmJS**: Blockchain interaction library

### Key Components

#### 1. Property Listing
```typescript
interface PropertyCard {
  property: FormattedPropertyInfo;
  onInvest: (propertyId: string) => void;
  onViewDetails: (propertyId: string) => void;
}
```

#### 2. Investment Interface
```typescript
interface InvestmentForm {
  propertyId: string;
  tokenCount: number;
  maxAmount: number;
  agreedToTerms: boolean;
}
```

#### 3. Portfolio Dashboard
```typescript
interface PortfolioSummary {
  totalInvested: number;
  currentValue: number;
  totalYieldReceived: number;
  numberOfProperties: number;
  holdings: FormattedTokenHolder[];
}
```

### State Management

Redux store structure:
```typescript
interface RootState {
  wallet: WalletState;
  properties: PropertiesState;
  portfolio: PortfolioState;
  ui: UIState;
}
```

### Contract Integration

The frontend uses a service layer to interact with smart contracts:

```typescript
class ContractService {
  async getProperty(): Promise<PropertyInfo>;
  async purchaseTokens(msg: PurchaseTokensMsg, funds: Coin[]): Promise<TransactionResult>;
  async getTokenHolder(address: string): Promise<TokenHolder | null>;
  async calculatePurchaseCost(tokenCount: string): Promise<PurchaseCostResponse>;
}
```

## Backend Architecture

### API Design

RESTful API with the following endpoints:

#### Properties
- `GET /api/properties` - List all properties with filtering and pagination
- `GET /api/properties/:id` - Get specific property details
- `POST /api/properties` - Create new property (admin only)
- `PUT /api/properties/:id` - Update property information
- `DELETE /api/properties/:id` - Remove property (admin only)

#### Portfolio
- `GET /api/portfolio` - Get user's portfolio summary
- `GET /api/portfolio/holdings` - Get detailed holdings information
- `GET /api/portfolio/transactions` - Get transaction history
- `GET /api/portfolio/yield-history` - Get yield distribution history

#### Analytics
- `GET /api/analytics/platform-stats` - Platform-wide statistics
- `GET /api/analytics/property-performance/:id` - Property performance metrics
- `GET /api/analytics/market-trends` - Market trend analysis

### Database Schema

#### Properties Table
```sql
CREATE TABLE properties (
    id UUID PRIMARY KEY,
    contract_address VARCHAR NOT NULL UNIQUE,
    property_id VARCHAR NOT NULL UNIQUE,
    name VARCHAR NOT NULL,
    address TEXT NOT NULL,
    total_value BIGINT NOT NULL,
    total_tokens BIGINT NOT NULL,
    manager_address VARCHAR NOT NULL,
    expected_yield DECIMAL(5,4) NOT NULL,
    status VARCHAR NOT NULL,
    metadata_uri TEXT,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);
```

#### Token Holders Table
```sql
CREATE TABLE token_holders (
    id UUID PRIMARY KEY,
    property_id UUID REFERENCES properties(id),
    holder_address VARCHAR NOT NULL,
    token_count BIGINT NOT NULL,
    invested_amount BIGINT NOT NULL,
    first_acquired TIMESTAMP NOT NULL,
    last_acquired TIMESTAMP NOT NULL,
    total_yield_received BIGINT DEFAULT 0,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW(),
    UNIQUE(property_id, holder_address)
);
```

#### Yield Distributions Table
```sql
CREATE TABLE yield_distributions (
    id UUID PRIMARY KEY,
    property_id UUID REFERENCES properties(id),
    distribution_id VARCHAR NOT NULL UNIQUE,
    total_amount BIGINT NOT NULL,
    amount_per_token DECIMAL(20,10) NOT NULL,
    period VARCHAR NOT NULL,
    yield_type VARCHAR NOT NULL,
    distributed_at TIMESTAMP NOT NULL,
    notes TEXT,
    created_at TIMESTAMP DEFAULT NOW()
);
```

### Authentication & Authorization

JWT-based authentication with role-based access control:

```typescript
interface AuthToken {
  userId: string;
  walletAddress: string;
  roles: string[];
  exp: number;
}

enum UserRole {
  USER = 'user',
  PROPERTY_MANAGER = 'property_manager',
  ADMIN = 'admin'
}
```

## Security Considerations

### Smart Contract Security

1. **Access Control**
   - Role-based permissions for sensitive operations
   - Multi-signature requirements for admin functions
   - Time-locked upgrades for critical parameters

2. **Input Validation**
   - Comprehensive validation of all inputs
   - Bounds checking for numerical values
   - Address validation for all recipient addresses

3. **Economic Security**
   - Ownership concentration limits
   - Minimum investment thresholds
   - Slippage protection for purchases

4. **Emergency Controls**
   - Pause functionality for emergency situations
   - Upgrade mechanisms for critical bug fixes
   - Fund recovery procedures

### Frontend Security

1. **Wallet Integration**
   - Secure wallet connection protocols
   - Transaction signing verification
   - Protection against phishing attacks

2. **Data Validation**
   - Client-side input validation
   - Server-side validation backup
   - XSS and CSRF protection

### Backend Security

1. **API Security**
   - Rate limiting to prevent abuse
   - Authentication required for sensitive endpoints
   - Input sanitization and validation

2. **Database Security**
   - Parameterized queries to prevent SQL injection
   - Encrypted sensitive data storage
   - Regular security audits

## Testing Strategy

### Smart Contract Testing

1. **Unit Tests**
   - Individual function testing
   - Edge case validation
   - Error condition testing

2. **Integration Tests**
   - End-to-end workflow testing
   - Multi-contract interaction testing
   - State consistency verification

3. **Property-Based Testing**
   - Invariant testing across random inputs
   - Fuzz testing for edge cases
   - Mathematical property verification

### Frontend Testing

1. **Component Tests**
   - Individual component behavior
   - Props and state management
   - User interaction handling

2. **Integration Tests**
   - Component interaction testing
   - API integration testing
   - Wallet connection testing

3. **E2E Tests**
   - Complete user workflow testing
   - Cross-browser compatibility
   - Performance testing

### Backend Testing

1. **API Tests**
   - Endpoint functionality testing
   - Authentication and authorization
   - Data validation testing

2. **Database Tests**
   - Data integrity testing
   - Performance testing
   - Migration testing

## Deployment Guide

### Prerequisites

1. **Development Environment**
   - Node.js 18+
   - Rust and Cargo
   - Andromeda CLI
   - Docker (optional)

2. **Blockchain Setup**
   - Andromeda testnet/mainnet access
   - Wallet with sufficient funds
   - Contract deployment permissions

### Deployment Process

1. **Smart Contract Deployment**
   ```bash
   # Build contracts
   cd contracts && cargo build --release
   
   # Deploy to testnet
   node scripts/deploy.js --network testnet
   
   # Deploy to mainnet
   node scripts/deploy.js --network mainnet
   ```

2. **Frontend Deployment**
   ```bash
   # Build frontend
   cd frontend && npm run build
   
   # Deploy to hosting service
   npm run deploy
   ```

3. **Backend Deployment**
   ```bash
   # Build backend
   cd backend && npm run build
   
   # Deploy to server
   npm run deploy
   ```

### Configuration

Environment variables for each component:

#### Frontend (.env)
```
REACT_APP_ANDROMEDA_RPC_URL=https://rpc.andromeda-1.andromeda.io
REACT_APP_CHAIN_ID=andromeda-1
REACT_APP_API_URL=https://api.tokenestate.io
```

#### Backend (.env)
```
NODE_ENV=production
PORT=8000
DATABASE_URL=postgresql://user:pass@host:5432/tokenestate
REDIS_URL=redis://host:6379
JWT_SECRET=your-secret-key
```

## Monitoring and Maintenance

### Performance Monitoring

1. **Smart Contract Monitoring**
   - Gas usage tracking
   - Transaction success rates
   - Contract state monitoring

2. **Frontend Monitoring**
   - Page load times
   - User interaction metrics
   - Error tracking

3. **Backend Monitoring**
   - API response times
   - Database performance
   - Error rates

### Maintenance Procedures

1. **Regular Updates**
   - Security patches
   - Feature enhancements
   - Performance optimizations

2. **Data Backup**
   - Regular database backups
   - Contract state snapshots
   - User data protection

3. **Incident Response**
   - Emergency procedures
   - Communication protocols
   - Recovery procedures

## Contributing

### Development Workflow

1. Fork the repository
2. Create a feature branch
3. Implement changes with tests
4. Submit pull request
5. Code review and approval
6. Merge to main branch

### Code Standards

- Follow TypeScript and Rust best practices
- Write comprehensive tests for all new features
- Include detailed documentation
- Use descriptive commit messages
- Maintain backward compatibility

### Review Process

All code changes require:
- Automated test passage
- Security review for smart contracts
- Performance impact assessment
- Documentation updates
- Peer code review approval

## Troubleshooting

### Common Issues

1. **Contract Deployment Failures**
   - Insufficient gas limits
   - Network connectivity issues
   - Permission problems

2. **Frontend Connection Issues**
   - Wallet connection problems
   - Network configuration errors
   - API endpoint issues

3. **Backend Performance Issues**
   - Database connection timeouts
   - Memory usage problems
   - API rate limiting

### Support Resources

- Documentation: [docs/](docs/)
- GitHub Issues: [github.com/tokenestate/issues](issues)
- Community Discord: [discord.gg/tokenestate](#)
- Email Support: support@tokenestate.io

---

This documentation provides a comprehensive overview of the TokenEstate platform architecture, implementation details, and operational procedures. For specific implementation questions, please refer to the inline code comments and additional documentation in the respective component directories.
